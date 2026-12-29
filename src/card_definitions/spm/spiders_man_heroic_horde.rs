// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersWithWebSlinging,
        &[
            Instruction::gain_life(3),
            Instruction::create_tokens(Card(5544), 2),
        ],
    )],
    extras: &CardExtras {
        web_slinging_cost: Some(ManaCost::with_symbols(4, &[ChoiceColor::Green; 2])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
