# Burning Man GIS Data Generator

This project contains two Rust crates for working with Burning Man's GIS data.

This app is not affiliated, endorsed, or verified by Burning Man Project.

## Crates

### `bm-model`

This crate defines the data structures that represent the various geographical features of Black Rock City, such as streets, toilets, and plazas. It is a `no_std` crate, meaning it can be used in embedded environments.

### `bm-data`

This crate provides the actual GIS data for Black Rock City. It uses the models from `bm-model` and is also a `no_std` crate. The data is generated from the [Burning Man Project's innovate-GIS-data repository](https://github.com/burningmantech/innovate-GIS-data) at compile time.

## License

The code in this repository is licensed under the Apache 2.0 License.

The GIS data is downloaded from the [Burning Man Project's innovate-GIS-data repository](https://github.com/burningmantech/innovate-GIS-data). The data is subject to the [Terms of Service for Burning Man APIs and Datasets](https://innovate.burningman.org/terms-of-service-for-burning-man-apis-and-datasets/).

As required by their terms, here is the copyright notice:

> Copyright (c) 2023 Burning Man Project. All rights reserved.
