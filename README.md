# **Rust Developer Challenge: High-Performance API with Concurrency**

This repository contains a simple REST API built with Axum. It provides user management (create, read, update, delete) in an in-memory database using DashMap. It also includes a modular code structure, validation with Validator, and an example of how to add unit tests and benchmarks using Criterion.

---

## Directory Structure
A typical layout might look like this:

```bash
.
├── benches
│   └── performance.rs        # Criterion-based benchmarks
├── src
│   ├── config.rs             # Configuration (env variables, etc.)
│   ├── errors.rs             # Error types and IntoResponse mapping
│   ├── handlers.rs           # Endpoint handlers for create, read, update, delete
│   ├── main.rs               # Entry point; builds and runs the Axum server
│   ├── models.rs             # Data models, validation structs, and AppState
│   ├── repository.rs         # CRUD logic with DashMap
│   └── utils.rs              # Helper functions (e.g., parse_uuid)
├── tests (optional)          # Could store integration tests or additional test files
├── .env.example              # Example environment file
├── Cargo.lock
├── Cargo.toml
└── README.md                 # Project documentation

```
---

## Table of Contents

- **Features**
- **Requirements**
- **Setup and Installation**
- **Configuration**
- **Running the Application**
- **Endpoints Documentation**

    - POST /users
    - GET /users
    - GET /users/:id
    - PUT /users/:id
    - DELETE /users/:id

- **Testing**
- **Benchmarking**

---

## Features
1. CRUD for Users:
    - Create, read, update, and delete users.
2. In-memory storage using a thread-safe DashMap.
3. Payload validation with Validator.
4. Error handling using thiserror and Axum’s IntoResponse.
5. Modular code structure (separate modules for config, errors, handlers, models, repository, and utils).
6. Unit tests for the critical functionalities.
7. Benchmarks using Criterion.

---

## Requirements
- **Rust** (1.60 or newer recommended)
- **Cargo** (bundled with Rust)
- **OpenSSL Development Libraries** (e.g. libssl-dev on Ubuntu/Debian)
- **pkg-config** (to help find system libraries)

For Ubuntu/Debian systems:
```bash
sudo apt-get update
sudo apt-get install -y libssl-dev pkg-config
```

---

## Setup and Installation

1. Install dependencies via Cargo (this will also build the project):
```bash
cargo build
```

2. (Optional) Create a `.env` file if you want to configure `HOST` or `PORT`. For example:
```makefile
HOST=0.0.0.0
PORT=3000
```

## Running the Application

To run the Axum server in development mode:
```bash
cargo run
```
The server will start listening at `http://127.0.0.1:3000` (or according to your environment variables).

You should see logs similar to:
```bash
INFO api: Server running on http://127.0.0.1:3000 
INFO api: Listening on 127.0.0.1:3000
```

### With DOCKER

- **BUILD:**
```bash
cd api-v7
docker build -t apirust -f docker/Dockerfile .
```

- **RUN:**
```bash
docker run --rm -it \
  -p 3000:3000 \
  --name api-rust \
  apirust
```

## Endpoints Documentation

Below is a brief overview of the CRUD endpoints. By default, the base URL is `http://127.0.0.1:3000`.

### POST `/users`

#### **Description:** Creates a new user.
#### **Request Body:**

```json
{
  "name": "string (1-100 chars)",
  "email": "valid email (<= 255 chars)",
  "age": 0-120
}
```

#### Responses:
- **201 CREATED:** Returns the created User object.
- **400 BAD REQUEST:** Validation errors or if user already exists (extremely rare unless you manually set an ID).

#### Example (using curl):
```bash
curl -X POST http://127.0.0.1:3000/users \
     -H "Content-Type: application/json" \
     -d '{
       "name": "Alice",
       "email": "alice@example.com",
       "age": 30
     }'
```

### GET `/users`
#### Description: Lists all users.
#### Responses:
- **200 OK:** Returns an array of User.

#### Example

```bash
curl -X GET http://127.0.0.1:3000/users
```

### GET `/users/:id`

- **Description:** Fetches a user by its UUID.

- **Path Parameter:** :id (string that should be a valid UUID).

- **Responses**:
    - **200 OK:** Returns the User.
    - **400 BAD REQUEST:** If the UUID is invalid.
    - **404 NOT FOUND:** If user does not exist.

#### Example:
```bash
curl http://127.0.0.1:3000/users/<UUID>

```

### PUT `/users/:id`
- **Description:** Updates an existing user’s fields (partial update).

- **Path Parameter:** :id (string that should be a valid UUID).

- **Request Body:**
```json
{
  "name": "string (>=1 char, optional)",
  "email": "valid email (optional)",
  "age": 0-120 (optional)
}
```

- **Responses**:
    - **200 OK:** Returns the updated User.
    - **400 BAD REQUEST:** Validation error (email invalid, etc.).
    - **404 NOT FOUND:** If user does not exist.

- **Example:**
```bash
curl -X PUT http://127.0.0.1:3000/users/<UUID> \
     -H "Content-Type: application/json" \
     -d '{
       "name": "Alice Updated",
       "age": 31
     }'
```

### DELETE `/users/:id`

- **Description:** Deletes a user by UUID.
- **Path Parameter:** :id (string that should be a valid UUID).

- **Responses:**
    - **204 NO CONTENT:** User successfully deleted.
    - **404 NOT FOUND:** If user does not exist.

- **Example:**
```bash
curl -X DELETE http://127.0.0.1:3000/users/<UUID>
```

## Testing
To run unit tests and integration tests:
```bash
cargo test
```
- By default, Rust will look for test modules (`#[cfg(test)]`) in your code and run them.
- If you see tests are being ignored, check if they are marked with `#[ignore]` or if you need to run `cargo test -- --ignored`.

The tests cover the repository (CRUD operations on the in-memory database), ensuring that user creation, retrieval, updates, and deletions work as expected.

## Benchmarking (cargo bench)

We use the Criterion crate for benchmarks, located in the `benches/` folder (e.g., `benches/performance.rs`).

1. **Ensure your server is running** (in another terminal window/tab) if your benchmarks perform real HTTP calls (e.g., using reqwest).

2. **Run benchmarks:**

```bash
cargo bench
```

Criterion will generate a detailed report in the directory `target/criterion/`.

#### Report from terminal:

```bash
Running benches/performance.rs (target/release/deps/performance-94844e7c2e9c01cc)
user_endpoints/create_user
                        time:   [96.610 µs 111.37 µs 128.76 µs]
                        change: [-3.9420% +16.229% +41.409%] (p = 0.16 > 0.05)
                        No change in performance detected.
Found 19 outliers among 100 measurements (19.00%)
  6 (6.00%) high mild
  13 (13.00%) high severe
```

## Benchmarking (wrk2)

#### Run:
```bash
wrk2 -t8 -c10000 -d60s -R10000 -L --script=post.lua http://localhost:3000/users
```

#### Results:
```bash
Running 1m test @ http://localhost:3000/users
  8 threads and 10000 connections
  Thread calibration: mean lat.: 5.424ms, rate sampling interval: 23ms
  Thread calibration: mean lat.: 5.541ms, rate sampling interval: 29ms
  Thread calibration: mean lat.: 5.050ms, rate sampling interval: 24ms
  Thread calibration: mean lat.: 4.931ms, rate sampling interval: 27ms
  Thread calibration: mean lat.: 4.972ms, rate sampling interval: 25ms
  Thread calibration: mean lat.: 5.295ms, rate sampling interval: 27ms
  Thread calibration: mean lat.: 5.607ms, rate sampling interval: 25ms
  Thread calibration: mean lat.: 5.450ms, rate sampling interval: 24ms
  Thread Stats   Avg      Stdev     Max   +/- Stdev
    Latency     4.17ms   31.28ms   1.05s    99.18%
    Req/Sec     1.27k     0.96k   52.42k    93.30%
  Latency Distribution (HdrHistogram - Recorded Latency)
 50.000%    1.38ms
 75.000%    2.08ms
 90.000%    5.93ms
 99.000%   31.31ms
 99.900%  609.28ms
 99.990%    1.01s 
 99.999%    1.05s 
100.000%    1.05s 

  Detailed Percentile spectrum:
       Value   Percentile   TotalCount 1/(1-Percentile)

       0.083     0.000000            1         1.00
       0.554     0.100000        43628         1.11
       0.762     0.200000        87343         1.25
       0.969     0.300000       130948         1.43
       1.172     0.400000       174530         1.67
       1.375     0.500000       218019         2.00
       1.483     0.550000       239944         2.22
       1.597     0.600000       261693         2.50
       1.726     0.650000       283502         2.86
       1.875     0.700000       305237         3.33
       2.079     0.750000       327064         4.00
       2.239     0.775000       337879         4.44
       2.515     0.800000       348823         5.00
       3.023     0.825000       359696         5.71
       3.713     0.850000       370596         6.67
       4.659     0.875000       381481         8.00
       5.235     0.887500       386930         8.89
       5.931     0.900000       392386        10.00
       6.747     0.912500       397820        11.43
       7.723     0.925000       403280        13.33
       8.879     0.937500       408758        16.00
       9.543     0.943750       411449        17.78
      10.375     0.950000       414176        20.00
      11.327     0.956250       416901        22.86
      12.487     0.962500       419622        26.67
      13.911     0.968750       422344        32.00
      14.775     0.971875       423708        35.56
      15.791     0.975000       425069        40.00
      17.135     0.978125       426431        45.71
      19.039     0.981250       427799        53.33
      21.647     0.984375       429162        64.00
      23.535     0.985938       429841        71.11
      25.775     0.987500       430521        80.00
      28.975     0.989062       431199        91.43
      32.687     0.990625       431883       106.67
      36.255     0.992188       432570       128.00
      38.527     0.992969       432904       142.22
      41.759     0.993750       433243       160.00
      46.079     0.994531       433583       182.86
      50.111     0.995313       433930       213.33
      54.047     0.996094       434265       256.00
      57.023     0.996484       434438       284.44
      67.007     0.996875       434605       320.00
     147.455     0.997266       434775       365.71
     290.559     0.997656       434948       426.67
     337.919     0.998047       435117       512.00
     363.263     0.998242       435203       568.89
     417.023     0.998437       435286       640.00
     482.303     0.998633       435371       731.43
     534.015     0.998828       435457       853.33
     620.031     0.999023       435542      1024.00
     664.063     0.999121       435584      1137.78
     705.535     0.999219       435627      1280.00
     749.055     0.999316       435669      1462.86
     791.039     0.999414       435712      1706.67
     835.583     0.999512       435755      2048.00
     856.063     0.999561       435776      2275.56
     877.055     0.999609       435797      2560.00
     900.095     0.999658       435818      2925.71
     921.599     0.999707       435840      3413.33
     942.079     0.999756       435862      4096.00
     952.831     0.999780       435872      4551.11
     962.559     0.999805       435882      5120.00
     976.383     0.999829       435895      5851.43
     986.623     0.999854       435904      6826.67
     997.375     0.999878       435915      8192.00
    1001.983     0.999890       435920      9102.22
    1007.103     0.999902       435925     10240.00
    1012.223     0.999915       435930     11702.86
    1017.855     0.999927       435936     13653.33
    1022.975     0.999939       435941     16384.00
    1027.071     0.999945       435944     18204.44
    1027.583     0.999951       435946     20480.00
    1032.191     0.999957       435949     23405.71
    1033.215     0.999963       435952     27306.67
    1036.799     0.999969       435955     32768.00
    1037.823     0.999973       435956     36408.89
    1038.335     0.999976       435957     40960.00
    1041.919     0.999979       435959     46811.43
    1042.431     0.999982       435960     54613.33
    1042.943     0.999985       435961     65536.00
    1043.455     0.999986       435962     72817.78
    1043.455     0.999988       435962     81920.00
    1047.039     0.999989       435963     93622.86
    1047.551     0.999991       435966    109226.67
    1047.551     0.999992       435966    131072.00
    1047.551     0.999993       435966    145635.56
    1047.551     0.999994       435966    163840.00
    1047.551     0.999995       435966    187245.71
    1047.551     0.999995       435966    218453.33
    1047.551     0.999996       435966    262144.00
    1047.551     0.999997       435966    291271.11
    1047.551     0.999997       435966    327680.00
    1047.551     0.999997       435966    374491.43
    1048.063     0.999998       435967    436906.67
    1048.063     1.000000       435967          inf
#[Mean    =        4.169, StdDeviation   =       31.279]
#[Max     =     1047.552, Total count    =       435967]
#[Buckets =           27, SubBuckets     =         2048]
----------------------------------------------------------
  571978 requests in 1.00m, 119.46MB read
  Socket errors: connect 0, read 0, write 0, timeout 5
Requests/sec:   9532.38
Transfer/sec:      1.99MB
```

### NOTES:
CPU used:
```bash
Model name: Intel(R) Core(TM) i7-8550U CPU @ 1.80GHz
```
- With more powerful hardware, better API performance can be achieved.
- Implement DashMap instead of HashMap to improve speed under concurrency.

Alexander Rubattino
