# Installing Forked Applications as Default Apps

This guide documents how to install a forked application (in this case, Cosmic Term) as a default application on Linux systems while avoiding conflicts with the existing system package.

## Problem Statement

When you fork an application and want to use your customized version as the default, you face several challenges:

1. **Package Manager Conflicts**: System package managers own `/usr/bin/` and will overwrite your custom binary on updates
2. **Name Collisions**: Your fork has the same binary name as the system package
3. **Desktop Integration**: The system already has desktop entries for the original application
4. **Default Application Setting**: The desktop environment needs to recognize your fork as a separate application choice

## Our Solution: User-Level Installation with Unique Identity

We implemented a **user-level installation** approach that creates a completely separate identity for the forked application while maintaining full desktop integration.

### Key Principles

1. **Separation of Concerns**: Keep user customizations separate from system packages
2. **Non-Destructive**: Don't modify or replace system files
3. **Coexistence**: Allow both system and custom versions to exist simultaneously
4. **Full Integration**: Provide complete desktop environment integration
5. **Easy Maintenance**: Make updates and rollbacks straightforward

## Step-by-Step Implementation

### 1. Build the Application in Release Mode

```bash
cargo build --release
```

**Why**: Release builds are optimized for performance and have smaller file sizes, making them suitable for daily use.

### 2. Install Binary with Unique Name

```bash
mkdir -p ~/.local/bin
cp target/release/cosmic-term ~/.local/bin/my-cosmic-term
chmod +x ~/.local/bin/my-cosmic-term
```

**Why Each Step**:
- `~/.local/bin/`: Standard location for user-installed binaries, automatically added to PATH in most distributions
- `my-cosmic-term`: Unique name prevents conflicts with system `cosmic-term`
- Executable permissions required for the binary to run

### 3. Create Custom Desktop Entry

```bash
mkdir -p ~/.local/share/applications
```

Create `~/.local/share/applications/my-cosmic-term.desktop`:

```ini
[Desktop Entry]
Name=My COSMIC Terminal
Comment=Forked COSMIC Terminal with custom keybindings
Exec=/home/<username>/.local/bin/my-cosmic-term
Terminal=false
Type=Application
StartupNotify=true
Icon=com.system76.CosmicTerm
Categories=COSMIC;System;TerminalEmulator;
Keywords=Command;Shell;Terminal;Fork;Custom;Keybindings;
```

**Note**: Replace `<username>` with your actual username, or use `$HOME/.local/bin/my-cosmic-term` for a more portable path.

**Key Design Decisions**:
- **Unique Name**: "My COSMIC Terminal" distinguishes it from the system version
- **Descriptive Comment**: Explains this is a customized fork
- **Absolute Path**: Full path to binary ensures reliability
- **Same Icon**: Reuses system icon for visual consistency
- **Additional Keywords**: "Fork", "Custom", "Keybindings" help with searching

### 4. Register Desktop Entry

```bash
update-desktop-database ~/.local/share/applications/
```

**Why**: Updates the desktop environment's application database so the new entry appears in application menus and default application settings.

### 5. Set as Terminal Alternative

```bash
sudo update-alternatives --install /usr/bin/x-terminal-emulator x-terminal-emulator ~/.local/bin/my-cosmic-term 70
```

**Why**:
- **Priority 70**: Higher than typical system packages (usually 50-60), making it the default choice
- **x-terminal-emulator**: Standard Debian/Ubuntu symlink for the default terminal
- **sudo required**: System-wide alternatives affect all users

## Technical Components Explained

### Linux Desktop Integration System

1. **Desktop Entries** (`*.desktop` files):
   - Define how applications appear in menus
   - Specify executable paths, names, icons, categories
   - Located in `/usr/share/applications/` (system) or `~/.local/share/applications/` (user)

2. **Alternatives System** (`update-alternatives`):
   - Manages symbolic links for generic commands
   - Allows multiple implementations of the same functionality
   - Priorities determine which version is used by default

3. **Application Database**:
   - Desktop environments maintain databases of available applications
   - `update-desktop-database` refreshes these databases
   - Enables applications to appear in launchers and default application settings

### File System Hierarchy

```
System Level:
/usr/bin/cosmic-term              # System binary
/usr/share/applications/          # System desktop entries
/etc/alternatives/                # System alternatives

User Level:
~/.local/bin/my-cosmic-term       # User binary  
~/.local/share/applications/      # User desktop entries
~/.local/share/                   # User data directory
```

## Benefits of This Approach

### ✅ Advantages

1. **Non-Destructive**: System packages remain untouched
2. **Update-Safe**: System updates won't overwrite your custom version
3. **Multi-User Safe**: Only affects the current user
4. **Full Integration**: Appears in all system menus and settings
5. **Easy Rollback**: Simple to disable or remove
6. **Version Coexistence**: Can switch between system and custom versions
7. **Standard Compliance**: Follows XDG Base Directory Specification

### ⚠️ Trade-offs

1. **User-Specific**: Must be installed separately for each user
2. **Manual Updates**: Must manually rebuild and reinstall when updating fork
3. **Path Dependencies**: Uses absolute paths (less portable)
4. **Disk Usage**: Duplicates binary storage

## Alternative Approaches (Not Recommended)

### 1. Direct System Binary Replacement

```bash
# DON'T DO THIS
sudo cp target/release/cosmic-term /usr/bin/cosmic-term
```

**Problems**:
- ❌ Overwritten by package updates
- ❌ Affects all users
- ❌ Package manager conflicts
- ❌ Difficult to rollback

### 2. Using Build Directory Path

```bash
# DON'T DO THIS  
Exec=/home/<username>/repos/cosmic-term/target/release/cosmic-term
```

**Problems**:
- ❌ Path changes on rebuild
- ❌ Not portable
- ❌ Requires keeping build directory
- ❌ Breaks if source directory moves

### 3. Symlinks in System Directories

```bash
# DON'T DO THIS
sudo ln -sf ~/.local/bin/my-cosmic-term /usr/bin/cosmic-term
```

**Problems**:
- ❌ Requires root access
- ❌ Package manager conflicts
- ❌ Affects all users

## Applying This to Other Applications

This approach works for any GUI application. Here's the general pattern:

### 1. For Any Rust Application

```bash
# Build
cargo build --release

# Install with unique name
cp target/release/ORIGINAL_NAME ~/.local/bin/my-ORIGINAL_NAME

# Create desktop entry
cat > ~/.local/share/applications/my-ORIGINAL_NAME.desktop << EOF
[Desktop Entry]
Name=My APPLICATION_NAME
Exec=$HOME/.local/bin/my-ORIGINAL_NAME
Icon=ORIGINAL_ICON_NAME
Type=Application
Categories=APPROPRIATE_CATEGORIES;
EOF

# Update desktop database
update-desktop-database ~/.local/share/applications/
```

### 2. For Applications with Alternatives

```bash
# Set as alternative with high priority
sudo update-alternatives --install /usr/bin/GENERIC_NAME GENERIC_NAME ~/.local/bin/my-ORIGINAL_NAME 70
```

### 3. Common Generic Names

- **Terminals**: `x-terminal-emulator`
- **Text Editors**: `editor`
- **Web Browsers**: `x-www-browser`
- **File Managers**: `x-file-manager`

## Maintenance and Updates

### Updating Your Fork

```bash
# Navigate to source directory
cd ~/path/to/your/cosmic-term-fork

# Pull latest changes, rebuild
git pull origin main
cargo build --release

# Reinstall binary
cp target/release/cosmic-term ~/.local/bin/my-cosmic-term
```

### Removing Your Installation

```bash
# Remove binary
rm ~/.local/bin/my-cosmic-term

# Remove desktop entry
rm ~/.local/share/applications/my-cosmic-term.desktop

# Update desktop database
update-desktop-database ~/.local/share/applications/

# Remove from alternatives
sudo update-alternatives --remove x-terminal-emulator ~/.local/bin/my-cosmic-term
```

### Checking Installation Status

```bash
# Verify binary
which my-cosmic-term
~/.local/bin/my-cosmic-term --version

# Check alternatives
update-alternatives --list x-terminal-emulator

# Verify desktop entry
ls ~/.local/share/applications/my-cosmic-term.desktop
```

## Troubleshooting

### Application Doesn't Appear in Settings

1. **Check desktop entry syntax**:
   ```bash
   desktop-file-validate ~/.local/share/applications/my-cosmic-term.desktop
   ```

2. **Update desktop database**:
   ```bash
   update-desktop-database ~/.local/share/applications/
   ```

3. **Restart desktop session** or log out/in

### Binary Not Found

1. **Check PATH includes ~/.local/bin**:
   ```bash
   echo $PATH | grep -o '\.local/bin'
   ```

2. **Add to PATH if missing**:
   ```bash
   echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.bashrc
   source ~/.bashrc
   ```

### Alternatives Not Working

1. **Check current alternative**:
   ```bash
   ls -la /usr/bin/x-terminal-emulator
   ```

2. **Manually configure**:
   ```bash
   sudo update-alternatives --config x-terminal-emulator
   ```

## Security Considerations

1. **Verify Source**: Only install forks from trusted sources
2. **Review Changes**: Understand modifications made to the original code
3. **Regular Updates**: Keep your fork updated with upstream security fixes
4. **Permissions**: User-level installation limits potential damage
5. **Backup**: Keep backups before major changes

## Best Practices

1. **Consistent Naming**: Use clear, descriptive names for custom applications
2. **Version Control**: Track your customizations with git
3. **Documentation**: Document your changes and installation process
4. **Testing**: Test thoroughly before setting as default
5. **Automation**: Consider scripting the installation process for easier updates

## Conclusion

This user-level installation approach provides a robust, safe method for installing forked applications as default system applications. It balances functionality with system integrity, making it suitable for both personal use and development workflows.

The key insight is treating your fork as a completely separate application rather than a replacement, which eliminates most compatibility and maintenance issues while providing full desktop integration.

---

*This guide was created as part of implementing custom keybindings in a Cosmic Term fork. The same principles apply to any application where you need to install a customized version alongside the system package.*

## Related Documentation

- [Custom Keybindings](keybindings.md) - Configure custom keybindings after installing your fork