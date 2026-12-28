// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 0,
                    relation: -1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                predicate: &TargetPredicate::OwnedByController,
            },
            min: 0,
            max: usize::MAX,
        }),
        &[Instruction::ReturnToHand],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17486)),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
