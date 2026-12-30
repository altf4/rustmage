pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::PutPlayerCountersScaled {
            players: PlayerSet::Controller,
            kind: PlayerCounterKind::Energy,
            amount: AmountValue::Fixed(3),
        }],
    )],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::ZERO,
            &[
                Instruction::ActivationPlayerCounterCost(PlayerCounterCost {
                    kind: PlayerCounterKind::Energy,
                    amount: 8,
                }),
                Instruction::AffectBattlefieldGroup {
                    group: BattlefieldGroup::OTHER_CREATURES,
                    predicates: &[],
                    effect: BattlefieldGroupEffect::ReturnToHand,
                },
            ],
        )
    }],
    ..CardRules::EMPTY
};
