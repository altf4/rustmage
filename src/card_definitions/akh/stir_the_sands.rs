// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card::from_catalogue_id(5258), 3)],
    ),
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        3,
        &[ChoiceColor::Black],
    ))],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfCycled,
        &[Instruction::create_tokens(Card::from_catalogue_id(5258), 1)],
    )],
    ..CardRules::EMPTY
};
