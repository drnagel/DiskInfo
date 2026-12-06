import SwiftUI

/// The S.M.A.R.T. attribute list with a status dot per row.
struct SmartTableView: View {
    let attributes: [SmartAttribute]

    var body: some View {
        Table(attributes) {
            TableColumn("") { attribute in
                Circle()
                    .fill(attribute.status.fill)
                    .frame(width: 10, height: 10)
                    .help(attribute.status.label)
                    .accessibilityLabel(attribute.status.label)
            }
            .width(22)
            TableColumn("ID") { attribute in
                Text(attribute.hexID).monospacedDigit()
            }
            .width(34)
            TableColumn("Attribute Name") { attribute in
                Text(CoreText.translate(attribute.name))
            }
            .width(min: 200, ideal: 290)
            TableColumn("Raw Value") { attribute in
                Text(attribute.display)
                    .monospacedDigit()
                    .textSelection(.enabled)
            }
            .width(min: 140, ideal: 220)
        }
        .frame(minHeight: 240)
        .clipShape(RoundedRectangle(cornerRadius: 8))
        .overlay(RoundedRectangle(cornerRadius: 8).strokeBorder(Palette.border))
    }
}
