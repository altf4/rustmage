// Search decline does not shuffle; the selected artifact's own mana value decides its destination.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(1),
        Instruction::search(SearchSpec {
            filter: SearchFilter::Artifact,
            maximum: 1,
            destination: SearchDestination::BattlefieldIfManaValueAtMostElseHand(2),
            tapped: false,
            reveal: true,
        }),
    ])],
    activated: &[ActivatedAbility::crew::<2>()],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 6,
            toughness: 5,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
