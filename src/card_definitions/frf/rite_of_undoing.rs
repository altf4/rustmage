pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Object(ObjectTarget {
                nonland: true,
                ..ObjectTarget::YOURS
            })),
            TargetSpec::one(TargetRule::Object(ObjectTarget {
                nonland: true,
                ..ObjectTarget::OPPONENTS
            })),
        ]),
        &[Instruction::all_targets(TargetMove::Hand)],
    ),
    extras: &CardExtras {
        has_delve: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
