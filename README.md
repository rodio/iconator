# Mainmatter Rust Assessment

> Please take no more than ~1 hour to complete this assignment. We’ll discuss your solutions in a call in a few days. Feel free to ask questions if the assignment is unclear at any point.

## Context

This repository contains a simple file-icon lookup library as may be used by IDEs for their project tree sidebar. `get_icon_for_file` and `get_icon_for_folder` accept a filepath and return the numeric ID of a corresponding icon if one is found. Each icon ID corresponds to an svg icon in `./icons`.

## Assignment

1. Implement a web server than allows users to query for file/folder icons over the network. 
2. Write a short (<= 1 page) design/implementation note describing:
  - Design choices and tradeoffs you made (high-level architecture, web server choice, libraries you picked etc.)
  - How you would productionize this service (deployment, observability, etc.)
  
Keep your audience in mind. We’re not interested in a perfect solution but one where we see your thought-process and working style in action.
  
You may add these notes at the end of this file if you wish.

## Notes

#### Web library

Axum, mostly because I'm more familiar with it, also it is very modular and allows to leverage a large ecosystem around it.

#### Other libraries

I always try to use the minimal amount of crates because of supply chain attacks. So I've only used tokio-, axum-, and serde-related crates here. thiserror or anyhow could be used to avoid error-related boilerplate code.

#### Architecture

Not much architecting in such a small app, but the idea was to use Rust's type system to encode as much user input validation as possible and get parse-related error handling from serde+axum "for free". As the app grows, we could add DTOs as well.

#### Productionize 

Axum's ecosystem would be useful for this. The [examples](https://github.com/tokio-rs/axum/tree/main/examples) directory of the Axum repository shows how to add logging, metrics, authentication, etc.

Deployment would depend on the existing infrastructure, the size of the app, its importance, and the projections of user growth, but such apps should almost always be containerized for reproducibility, isolation, ease of deployment. Could be deployed as a part of k8s cluster, or in a serverless environment.

For observability I would rely on widely-used OpenTelemetry standard and hook it up to Axum as middleware.

