pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::CANT_BE_BLOCKED,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::connive(Subject::Source, 1)],
    )],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                1,
                &[ChoiceColor::Blue, ChoiceColor::Black, ChoiceColor::Red],
            )),
            &[Instruction::TransformSource],
        )
    }],
    ..CardRules::EMPTY
};
