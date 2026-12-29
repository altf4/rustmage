pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Sacrificed {
            filter: SacrificeFilter::OTHER_CREATURE,
            own_turn: false,
        },
        &[Instruction::gain_life(1), Instruction::scry(1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::grow(Subject::Source, 2, 2)],
    )],
    ..CardRules::EMPTY
};
