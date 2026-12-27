// Direct typed behavior from the pinned Oracle and XMage sources.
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
        spectacle_cost: Some(ManaCost {
            colored: [0, 0, 1, 0, 0, 0],
            generic: 1,
        }),
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
