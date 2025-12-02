use std::io::{Read, Write};

use serialport::SerialPort;

#[derive(Debug, Default)]
pub struct SerialMock {
    buffer: Vec<u8>,
}

impl Write for SerialMock {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let n = buf.len();
        self.buffer.extend_from_slice(buf);

        Ok(n)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Read for SerialMock {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = buf.len();
        let read_amount = std::cmp::min(n, self.buffer.len());

        buf[0..read_amount].copy_from_slice(self.buffer.drain(0..read_amount).as_slice());

        Ok(read_amount)
    }
}

impl SerialPort for SerialMock {
    fn name(&self) -> Option<String> {
        unimplemented!()
    }

    fn baud_rate(&self) -> serialport::Result<u32> {
        unimplemented!()
    }

    fn data_bits(&self) -> serialport::Result<serialport::DataBits> {
        unimplemented!()
    }

    fn flow_control(&self) -> serialport::Result<serialport::FlowControl> {
        unimplemented!()
    }

    fn parity(&self) -> serialport::Result<serialport::Parity> {
        unimplemented!()
    }

    fn stop_bits(&self) -> serialport::Result<serialport::StopBits> {
        unimplemented!()
    }

    fn timeout(&self) -> std::time::Duration {
        unimplemented!()
    }

    fn set_baud_rate(&mut self, baud_rate: u32) -> serialport::Result<()> {
        unimplemented!()
    }

    fn set_data_bits(&mut self, data_bits: serialport::DataBits) -> serialport::Result<()> {
        unimplemented!()
    }

    fn set_flow_control(
        &mut self,
        flow_control: serialport::FlowControl,
    ) -> serialport::Result<()> {
        unimplemented!()
    }

    fn set_parity(&mut self, parity: serialport::Parity) -> serialport::Result<()> {
        unimplemented!()
    }

    fn set_stop_bits(&mut self, stop_bits: serialport::StopBits) -> serialport::Result<()> {
        unimplemented!()
    }

    fn set_timeout(&mut self, timeout: std::time::Duration) -> serialport::Result<()> {
        unimplemented!()
    }

    fn write_request_to_send(&mut self, level: bool) -> serialport::Result<()> {
        unimplemented!()
    }

    fn write_data_terminal_ready(&mut self, level: bool) -> serialport::Result<()> {
        unimplemented!()
    }

    fn read_clear_to_send(&mut self) -> serialport::Result<bool> {
        unimplemented!()
    }

    fn read_data_set_ready(&mut self) -> serialport::Result<bool> {
        unimplemented!()
    }

    fn read_ring_indicator(&mut self) -> serialport::Result<bool> {
        unimplemented!()
    }

    fn read_carrier_detect(&mut self) -> serialport::Result<bool> {
        unimplemented!()
    }

    fn bytes_to_read(&self) -> serialport::Result<u32> {
        Ok(self.buffer.len() as u32)
    }

    fn bytes_to_write(&self) -> serialport::Result<u32> {
        unimplemented!()
    }

    fn clear(&self, buffer_to_clear: serialport::ClearBuffer) -> serialport::Result<()> {
        unimplemented!()
    }

    fn try_clone(&self) -> serialport::Result<Box<dyn SerialPort>> {
        unimplemented!()
    }

    fn set_break(&self) -> serialport::Result<()> {
        unimplemented!()
    }

    fn clear_break(&self) -> serialport::Result<()> {
        unimplemented!()
    }
}
