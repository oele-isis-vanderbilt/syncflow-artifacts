# SyncFlow artifacts

## Motivation
When a syncflow integrated livekit agent publishes something to its data channel, it is topical and there can be multiple artifact kinds. However, inorder to generate meaningful insights for either an LLM or by a third party service. A queriable layer that persists these artifiacts till the session's lifetime (configurable) is needed. This is where the service comes in. Below is the planned architecture.

<p align="center">
	<img src="iamges/arch.png" alt="SyncFlow artifacts listener architecture">
</p>

## Step by step development Guide
1. Define agent artifacts data models
2. Develop a redis populiation and query layer
3. Develop session listener for SyncFlow that utilizes the redis population layer
4. Develop appropriate routes for querying
5. Lookup advanced search mechanisms