use fat32rs::disk::{BlockIO, Disk, Error, Result};
use fat32rs::models::File;
use stm32f4xx_hal::sdio::{SdCard, Sdio};

pub struct DataLogger {
    disk: Disk<SDCardBackedDevice>,
    file: File,
}

impl DataLogger {
    pub fn log(&mut self, data: &[u8]) -> Result<()> {
        self.file = self.disk.append_to_file(&mut self.file, data)?;
        Ok(())
    }
}

struct SDCardBackedDevice {
    sdcard: Sdio<SdCard>,
}

impl SDCardBackedDevice {
    fn new(sdcard: Sdio<SdCard>) -> Self {
        Self { sdcard }
    }
}

impl BlockIO for SDCardBackedDevice {
    fn read_block(&mut self, byte_offset: u64) -> Result<[u8; 512]> {
        let block_address = (byte_offset / 512) as u32;
        let mut block = [0u8; 512];
        let read_result = self.sdcard.read_block(block_address, &mut block);
        read_result.map_err(|_| Error::ReadError)?;
        Ok(block)
    }

    fn write_block(&mut self, byte_offset: u64, data: [u8; 512]) -> Result<()> {
        let block_address = (byte_offset / 512) as u32;

        let write_result = self.sdcard.write_block(block_address, &data);
        write_result.map_err(|_| Error::WriteError)?;
        Ok(())
    }
}

fn find_log_file(disk: &mut Disk<SDCardBackedDevice>) -> Option<File> {
    match disk.get_root_file_by_name(pad_or_truncate_to_11_bytes("LOG")) {
        None => None,
        Some(result) => match result {
            Ok(file) => Some(file),
            Err(_) => None,
        },
    }
}

fn pad_or_truncate_to_11_bytes(input: &str) -> [u8; 11] {
    let mut result = [b' '; 11];
    let bytes = input.as_bytes();
    let len = core::cmp::min(bytes.len(), 8);
    result[..len].copy_from_slice(&bytes[..len]);
    result
}

pub fn create_logger(sdio: Sdio<SdCard>) -> Result<DataLogger> {
    let device = SDCardBackedDevice::new(sdio);
    let mut disk = Disk::new(device);
    disk.init()?;

    let log_file = match find_log_file(&mut disk) {
        Some(file) => Ok(file),
        None => match disk.create_file(pad_or_truncate_to_11_bytes("LOG")) {
            Ok(file) => Ok(file),
            Err(e) => Err(e),
        },
    }?;

    let logger = DataLogger {
        disk,
        file: log_file,
    };

    Ok(logger)
}
