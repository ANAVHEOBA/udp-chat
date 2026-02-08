Project Overview

This project is a UDP-based peer-to-peer chat app written in Rust. Unlike traditional TCP-based chat applications, this app uses UDP, which is:

Connectionless: No handshake, low overhead.

Unreliable: Messages may arrive out of order, may be duplicated, or lost.

Fast: Great for lightweight, real-time applications.

The app allows multiple users to communicate directly via their IP address and port without requiring a central server.