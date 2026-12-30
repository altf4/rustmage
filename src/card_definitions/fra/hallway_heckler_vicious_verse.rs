// Direct typed rules from pinned Oracle and XMage; gated pending tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::TAP
        },
        &[Instruction::draw(1)],
    )],
    extras: &CardExtras {
        enters_prepared: true,
        prepared_spell: Some(Card(5447)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
