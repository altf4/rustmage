pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(2)),
        &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::GRAVEYARD_CARDS,
                    minimum: Some(7),
                    maximum: None,
                },
                skip: 3,
            },
            Instruction::DESTROY,
            Instruction::affect_group(
                BattlefieldGroup::CREATURES,
                BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(1),
                    players: GroupDamagePlayers::AfterPermanents(PlayerSet::Each),
                    target_amount: 0,
                },
            ),
            Instruction::Skip(1),
            Instruction::DESTROY,
        ],
    ),
    ..CardRules::EMPTY
};
