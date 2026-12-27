// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: 2,
        }),
        &[Instruction::ReturnToHand],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11587)),
        cost_alternatives: &[
            ManaCost {
                colored: [0, 0, 1, 0, 1, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 0, 0, 0, 2, 0],
                generic: 0,
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
