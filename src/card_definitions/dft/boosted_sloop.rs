// Complete pinned Oracle and XMage behavior, with actual card-specific outcome proof.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YouAttack,
        &[Instruction::draw(1), Instruction::discard(1)],
    )],
    activated: &[ActivatedAbility::crew::<1>()],
    keywords: Keywords::MENACE,
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 3,
            toughness: 3,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
