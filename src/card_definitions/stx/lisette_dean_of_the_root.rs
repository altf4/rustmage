pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LifeGained {
            first_only: false,
            own_turn: false,
        },
        &[
            Instruction::may_pay(&[ResolutionCost::mana(generic(1))], 2),
            Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::AddCounters {
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::Fixed(1),
                    remember: true,
                },
            ),
            Instruction::GrantRememberedCreatures(Keywords::TRAMPLE),
        ],
    )],
    ..CardRules::EMPTY
};
