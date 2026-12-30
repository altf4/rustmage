pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::other_enters_you(EntryPredicate::subtypes(&["Spirit"])),
        &[Instruction::gain_life(2)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::White])),
        &[Instruction::create_tokens(Card::from_catalogue_id(5342), 1)],
    )],
    ..CardRules::EMPTY
};
