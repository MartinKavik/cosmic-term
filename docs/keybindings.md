# Custom Keybindings in Cosmic Term

This document describes the custom keybinding system implemented in Cosmic Term, which allows users to configure text input keybindings similar to Ghostty and other modern terminals.

## Quick Setup for Testing 🚀

To quickly test the most common keybinding (Shift+Enter for multi-line input):

```bash
# Create config directory
mkdir -p ~/.config/cosmic/com.system76.CosmicTerm/v1/

# Add basic Shift+Enter keybinding
echo '{
    "shift+enter": "text:\\\n",
}' > ~/.config/cosmic/com.system76.CosmicTerm/v1/custom_keybinds

# Test: Open Cosmic Term and press Shift+Enter
# You should see \<newline> appear instead of command execution
```

## Overview

Cosmic Term now supports configurable keybindings that can send custom text to the terminal. This is particularly useful for:
- Multi-line input (Shift+Enter for newlines)
- Special characters and symbols
- Custom text snippets or shortcuts
- Terminal-specific workflows

## Configuration Setup

Cosmic Term starts with no custom keybindings configured. To use custom keybindings like Shift+Enter for multi-line input, you need to manually configure them.

Common keybinding to add:
- **Shift+Enter**: Insert a literal backslash and newline (`\\\n`) for multi-line commands without executing (like Ghostty and Wezterm)

## Configuration Format

Custom keybindings are configured in the Cosmic Term configuration file located at:
`~/.config/cosmic/com.system76.CosmicTerm/v1/custom_keybinds`

The configuration uses RON (Rusty Object Notation) format:

```ron
{
    "modifier+key": "action:value",
    "another+key": "action:value",
}
```

**Note**: Changes to this file are automatically reloaded without restarting Cosmic Term!

### Runtime Configuration Benefits

- ✅ **No recompilation needed** - Edit config file and use immediately
- ✅ **Empty by default** - No predefined keybindings, configure as needed
- ✅ **Live reloading** - Changes apply without restart
- ✅ **RON format** - Human-readable with comment support
- ✅ **Cosmic DE integration** - Uses standard config system

### Supported Modifiers

- `shift` - Shift key
- `ctrl` or `control` - Control key  
- `alt` - Alt key
- `super`, `meta`, or `cmd` - Super/Windows/Command key

Modifiers can be combined with `+`, for example: `ctrl+shift+key`

### Supported Keys

- **Special Keys**: `enter`, `return`, `space`, `tab`, `backspace`, `escape`, `esc`
- **Character Keys**: Any single character (e.g., `a`, `1`, `[`)
- **Case**: Characters are automatically converted to uppercase for consistency

### Supported Actions

Currently, the following action types are supported:

#### Text Actions (`text:`)
Sends literal text to the terminal.

**Format**: `"text:content"`

**Escape Sequences**:
- `\n` - Newline
- `\t` - Tab
- `\r` - Carriage return

## Examples

### Basic Examples

```ron
{
    // Shift+Enter for multi-line commands (like Ghostty/Wezterm)
    "shift+enter": "text:\\\n",
    
    // Insert common symbols
    "ctrl+shift+p": "text:│",  // Pipe character
    "alt+space": "text: ",     // Non-breaking space
    
    // Multi-character text
    "ctrl+alt+h": "text:Hello, World!",
}
```

### Advanced Examples

```ron
{
    // Git shortcuts
    "ctrl+alt+g": "text:git status\n",
    "ctrl+alt+c": "text:git commit -m \"",
    
    // Programming symbols
    "alt+minus": "text:→",     // Arrow symbol
    "alt+equal": "text:≠",     // Not equal
    
    // Multi-line templates
    "ctrl+alt+t": "text:#!/bin/bash\nset -euo pipefail\n\n",
}
```

## Implementation Details

### Architecture

The custom keybinding system consists of several components:

1. **Configuration Structure** (`src/config.rs`)
   - `custom_keybinds: BTreeMap<String, String>` field added to `Config` struct
   - Defaults to empty map - no predefined keybindings

2. **Keybinding Parser** (`src/key_bind.rs`)
   - `parse_custom_keybind()` - Parses keybind strings into structured format
   - `load_custom_keybinds()` - Loads custom keybindings from config
   - `CustomKeybind` and `CustomAction` types for type safety

3. **Terminal Integration** (`src/terminal_box.rs`)
   - Custom keybindings checked in keyboard event handler
   - Text actions send bytes directly to terminal via `input_scroll()`
   - Integrated with existing `TerminalBox` widget

4. **Main Application** (`src/main.rs`)
   - Custom keybindings loaded from config and passed to terminal widgets
   - Automatic reload when configuration changes via cosmic_config subscription

### Code Flow

1. **Configuration Loading**: 
   - Cosmic config system loads existing config file (if present)
   - Empty keybindings map by default - user must configure manually
   - Config saved to `~/.config/cosmic/com.system76.CosmicTerm/v1/custom_keybinds` when modified

2. **Parsing**: Keybind strings parsed into structured `KeyBind` and `CustomAction` objects

3. **Event Handling**: Keyboard events checked against custom keybindings before default processing

4. **Action Execution**: Matching keybindings execute their associated actions (e.g., send text to terminal)

5. **Live Updates**: Config subscription automatically reloads changes without restart

### Key Files Modified

- `src/config.rs` - Added `custom_keybinds` field to Config struct
- `src/key_bind.rs` - Implemented parsing and loading functions
- `src/terminal_box.rs` - Added custom keybinding handling to keyboard events
- `src/main.rs` - Integrated custom keybindings into terminal widget creation

## Usage

### Via Configuration File

1. **Locate Config File**: 
   ```bash
   ~/.config/cosmic/com.system76.CosmicTerm/v1/custom_keybinds
   ```

2. **Create/Edit Config File**: 
   - Create the file if it doesn't exist, or edit existing file with your text editor
   - Use RON format (similar to JSON but with comments support)
   - Start with an empty `{}` if creating from scratch

3. **Example: Add Shift+Enter for Multi-line Input**:
   ```bash
   # Create the config file
   mkdir -p ~/.config/cosmic/com.system76.CosmicTerm/v1/
   
   # Add shift+enter keybinding
   echo '{
       "shift+enter": "text:\\\n",
   }' > ~/.config/cosmic/com.system76.CosmicTerm/v1/custom_keybinds
   ```
   
   Or edit manually:
   ```bash
   $EDITOR ~/.config/cosmic/com.system76.CosmicTerm/v1/custom_keybinds
   ```

4. **Apply Changes**: 
   - **No restart needed!** Changes are automatically reloaded
   - Just save the file and start using the new keybindings

### Via Settings UI
A graphical interface for keybinding configuration may be added in a future release.

### Testing Keybindings

To test your custom keybindings:

1. Open Cosmic Term
2. Press your configured key combination
3. Verify the expected text is inserted into the terminal

## Troubleshooting

### Keybinding Not Working

1. **Check Syntax**: Ensure proper RON syntax in config file
2. **Case Sensitivity**: Key names should be lowercase (except single characters)  
3. **Conflicts**: Check for conflicts with system or existing application keybindings
4. **Live Reload**: Changes are automatically applied without restart

### Common Issues

- **Invalid Modifier**: Use `ctrl` not `control` in most cases (both are supported)
- **Special Characters**: Some characters may need to be escaped in the config file
- **System Conflicts**: Some key combinations may be captured by the window manager

## Compatibility

### Ghostty Compatibility

The keybinding format is inspired by Ghostty and supports similar syntax:
- `keybind = shift+enter=text:\\\n` (Ghostty format) 
- `"shift+enter": "text:\\\n"` (Cosmic Term RON format)

### Existing Keybindings

Custom keybindings are checked before default application keybindings, allowing users to override built-in behavior while maintaining backward compatibility.

## Future Enhancements

Potential future improvements:

1. **UI Configuration**: Settings interface for managing custom keybindings  
2. **More Action Types**: Support for running commands, clipboard operations, etc.
3. **Conditional Keybindings**: Context-aware keybindings (e.g., only in certain directories)
4. **Import/Export**: Ability to share keybinding configurations
5. **Validation**: Better error messages for invalid keybinding syntax

## Contributing

When contributing to the keybinding system:

1. **Maintain Compatibility**: Ensure existing configurations continue to work
2. **Add Tests**: Include unit tests for parsing and configuration loading
3. **Update Documentation**: Keep this file updated with new features
4. **Follow Patterns**: Use existing Cosmic Term architecture patterns

## Examples of Use Cases

### Shell Scripting
```ron
{
    "ctrl+alt+s": "text:#!/bin/bash\\nset -euo pipefail\\n",
    "ctrl+alt+f": "text:for i in {1..10}; do\\n    echo $i\\ndone",
}
```

### Development Workflows
```ron
{
    "ctrl+alt+b": "text:cargo build\\n",
    "ctrl+alt+t": "text:cargo test\\n",
    "ctrl+alt+r": "text:cargo run\\n",
}
```

### System Administration
```ron
{
    "ctrl+alt+l": "text:sudo tail -f /var/log/syslog\\n",
    "ctrl+alt+p": "text:ps aux | grep ",
    "ctrl+alt+d": "text:df -h\\n",
}
```

This documentation provides a comprehensive overview of the custom keybinding system and should help users understand and utilize this powerful feature.