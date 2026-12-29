pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Thraben Charm deals damage equal to twice the number of creatures you control to target creature.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage_amount(AmountValue::Sum(&[
                AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
                AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
            ]))],
        },
        SpellMode {
            text: "Destroy target enchantment.",
            targets: one(TargetRule::ENCHANTMENT),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Exile any number of target players' graveyards.",
            targets: TargetPlan::up_to(usize::MAX, TargetRule::PLAYER),
            program: &[Instruction::ExileGraveyard(PlayerSet::Targeted)],
        },
    ]),
    ..CardRules::EMPTY
};
