# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a JavaScript Simon Says game project. The directory name suggests this is intended to be a web-based implementation of the classic Simon Says memory game.

## Project Structure

Currently, this is an empty project directory. When implementing the Simon Says game, the typical structure would include:

- HTML file for the game interface
- CSS file for styling the game board and buttons
- JavaScript file for game logic, sound effects, and user interactions
- Assets directory for sound files (beeps for different colored buttons)

## Development Commands

Since this is a new JavaScript project, common development patterns would include:

- If using Node.js: `npm init` to initialize package.json
- If using a build tool: Setup webpack, vite, or similar
- For testing: Setup Jest or similar testing framework
- For linting: Setup ESLint configuration

## Game Architecture

The Simon Says game typically consists of:

1. **Game State Management**: Current sequence, player input, game level, score
2. **UI Components**: Colored buttons (typically 4), display for score/level, start/reset buttons
3. **Game Logic**: Sequence generation, input validation, difficulty progression
4. **Audio System**: Sound effects for each button color and game events
5. **Animation System**: Button highlighting and visual feedback

## Key Implementation Considerations

- Use event listeners for button clicks and keyboard input
- Implement timing mechanisms for sequence playback and user input timeout
- Consider using Web Audio API or HTML5 audio for sound effects
- Implement progressive difficulty (faster sequences, more colors)
- Handle game states (waiting, playing sequence, accepting input, game over)