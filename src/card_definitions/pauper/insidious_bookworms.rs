pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::PLAYER),
        program: &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost::with_symbols(
                    1,
                    &[ChoiceColor::Black],
                ))],
                1,
            ),
            Instruction::DiscardRandom(PlayerSet::Targeted, 1),
        ],
    }],
    ..CardRules::EMPTY
};
