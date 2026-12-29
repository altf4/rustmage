// Direct typed behavior from complete pinned Oracle and XMage sources.
const CREATURES: CountFilter = CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 1,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Deal damage equal to your creatures and Vehicles",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::Damage(AmountValue::Stat(
                StatValue::CountUnion(&[
                    CREATURES,
                    CountFilter {
                        kind: 0,
                        subtype: Some("Vehicle"),
                        ..CREATURES
                    },
                ]),
            ))],
        },
        SpellMode {
            text: "Destroy target artifact",
            targets: one(object(16)),
            program: &[Instruction::DESTROY],
        },
    ]),
    ..CardRules::EMPTY
};
