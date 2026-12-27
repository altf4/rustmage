// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Filtered {
                base: &TargetRule::Filtered {
                    base: &TargetRule::Object {
                        zone: TargetZone::Graveyard,
                        kinds: 0,
                        relation: 0,
                        other: false,
                        nonland: false,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    },
                    predicate: &TargetPredicate::ColorCount(ColorCount::OtherThan(0)),
                },
                predicate: &TargetPredicate::ColorCount(ColorCount::OtherThan(1)),
            },
            min: 0,
            max: 3,
        }),
        &[Instruction::ReturnToHand, Instruction::ExileResolvingSpell],
    ),
    ..CardRules::EMPTY
};
