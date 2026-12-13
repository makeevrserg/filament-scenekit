pub mod file {
    pub use manifest_file_conversion::convert_manifest_file;
    mod manifest_file_conversion;
}

pub mod model {
    pub use conversion_error::ConversionError;
    mod conversion_error;
}

pub mod util {
    pub use manifest_conversion::{convert_manifest_json, convert_manifest_value};
    mod manifest_conversion;
}

#[cfg(test)]
#[path = "../test"]
mod test {
    mod file {
        mod manifest_file_conversion_test;
    }

    mod util {
        mod manifest_conversion_test;
    }
}
