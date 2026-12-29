pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::LAND),
        &[
            Instruction::If {
                guard: StepGuard::at_least(StatValue::GRAVEYARD_CARDS, 7),
                skip: 3,
            },
            Instruction::DESTROY,
            Instruction::affect_group(
                BattlefieldGroup::CREATURES,
                BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(1),
                    players: GroupDamagePlayers::AfterPermanents(PlayerSet::Each),
                    target_amount: 0,
                    exile_if_dies: None,
                },
            ),
            Instruction::Skip(1),
            Instruction::DESTROY,
        ],
    ),
    ..CardRules::EMPTY
};
