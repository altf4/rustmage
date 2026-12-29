pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksWithTotalPowerAtLeast(6),
        &[Instruction::draw(1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green])),
        &[Instruction::ChangeSourceCreatureForm(AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Named(&["Werewolf"]),
            base: Some((5, 3)),
            keywords: Keywords::TRAMPLE,
            duration: AnimationDuration::EndOfTurn,
        })],
    )],

    ..CardRules::EMPTY
};
