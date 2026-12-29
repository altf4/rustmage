pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::ControlledBy {
                players: PlayerSet::Opponent,
                kinds: 65,
            },
            BattlefieldGroupEffect::Damage {
                amount: AmountValue::Fixed(1),
                players: GroupDamagePlayers::BeforePermanents(PlayerSet::Opponent),
                target_amount: 0,
            },
        )],
    ),
    ..CardRules::EMPTY
};
