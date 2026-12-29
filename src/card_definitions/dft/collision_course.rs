// Direct typed behavior from complete pinned Oracle and XMage sources.
const CREATURES: CountFilter = CountFilter::controlled(CREATURE_KIND);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Deal damage equal to your creatures and Vehicles",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage_amount(AmountValue::Stat(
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
            targets: one(TargetRule::ARTIFACT),
            program: &[Instruction::DESTROY],
        },
    ]),
    ..CardRules::EMPTY
};
