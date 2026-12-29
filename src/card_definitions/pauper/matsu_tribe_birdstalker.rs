pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SourceDealtCombatDamageToCreature,
        &[Instruction::TapEventObjectAndSkipNextUntap],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green])),
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::REACH,
        }],
    )],
    ..CardRules::EMPTY
};
