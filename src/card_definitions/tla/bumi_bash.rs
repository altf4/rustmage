// Direct typed behavior from the paired Oracle and pinned XMage sources.
const LAND: TargetRule = TargetRule::LAND;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Deal damage to target creature",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage_amount(AmountValue::Stat(
                StatValue::CONTROLLER_LANDS,
            ))],
        },
        SpellMode {
            text: "Destroy target land creature or nonbasic land",
            targets: one(TargetRule::Union(&[
                TargetRule::Filtered {
                    base: &LAND,
                    predicate: &TargetPredicate::Kinds(CREATURE_KIND),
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
