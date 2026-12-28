pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Any),
            TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            }),
        ]),
        &[
            Instruction::Damage(AmountValue::ChosenX),
            Instruction::SelectGroup(1),
            Instruction::Draw(PlayerSet::Targeted, AmountValue::ChosenX),
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card(11524)),
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
