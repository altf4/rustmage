pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersFromYourGraveyard,
        &[
            Instruction::may(2),
            Instruction::DiscardHand(PlayerSet::Controller),
            Instruction::draw(3),
        ],
    )],
    activated: &[ActivatedAbility::unearth(ManaCost::with_symbols(
        3,
        &[ChoiceColor::Red; 2],
    ))],
    keywords: Keywords::DOUBLE_STRIKE,
    ..CardRules::EMPTY
};
