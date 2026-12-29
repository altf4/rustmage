// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::REACH.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility::enters(&[Instruction::search(
        SearchSpec::reveal_to_hand(SearchFilter::Subtype("Forest"), 2),
    )])],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(6, &[ChoiceColor::Green; 2])),
            &[Instruction::ExileBattlefieldSourceReturn {
                transformed: true,
                under_owner: true,
            }],
        )
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
