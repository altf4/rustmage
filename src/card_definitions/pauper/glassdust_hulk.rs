pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_OTHER_ARTIFACT_ENTERS,
        &[
            Instruction::grow(Subject::Source, 1, 1),
            Instruction::cannot_be_blocked(Subject::Source),
        ],
    )],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        cycling: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                alternatives: &[ManaCost::with_symbols(0, &[ChoiceColor::Blue])],
                discard: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White]))
            },
            &[Instruction::draw(1)],
        )
    }],
    ..CardRules::EMPTY
};
