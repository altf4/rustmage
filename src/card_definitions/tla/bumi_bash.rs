// Direct typed behavior from the paired Oracle and pinned XMage sources.
const LAND: TargetRule = object(2);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Deal damage to target creature",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::Damage(AmountValue::Stat(
                StatValue::CONTROLLER_LANDS,
            ))],
        },
        SpellMode {
            text: "Destroy target land creature or nonbasic land",
            targets: one(TargetRule::Union(&[
                TargetRule::Filtered {
                    base: &LAND,
                    predicate: &TargetPredicate::Kinds(1),
                },
                TargetRule::Filtered {
                    base: &LAND,
                    predicate: &TargetPredicate::Nonbasic,
                },
            ])),
            program: &[Instruction::DESTROY],
        },
    ]),
    ..CardRules::EMPTY
};
