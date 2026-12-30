// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_FIRST_MAIN,
        &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed([0, 1, 0, 1, 0, 0]),
            quality: &ManaQuality::restricted(ManaRestriction::InstantSorcery),
        })],
    )],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(
            0,
            &[ChoiceColor::Blue, ChoiceColor::Blue, ChoiceColor::Red],
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
