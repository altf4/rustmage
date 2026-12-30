pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::OPPOSING_CREATURES_OR_PLANESWALKERS,
            BattlefieldGroupEffect::Damage {
                amount: AmountValue::Fixed(1),
                players: GroupDamagePlayers::BeforePermanents(PlayerSet::Opponent),
                target_amount: 0,
                exile_if_dies: None,
            },
        )],
    ),
    ..CardRules::EMPTY
};
