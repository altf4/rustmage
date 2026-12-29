// Directly authored from the full pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND,
            max_mana: 4,
            ..ObjectTarget::YOUR_GRAVEYARD
        })),
        &[Instruction::return_targets(ReturnSpec::OWNER)],
    ),
    extras: &CardExtras {
        teamwork: Some(TeamworkSpec {
            minimum: 4,
            paid_targets: Some(one(TargetRule::in_your_graveyard(CREATURE_KIND))),
            normal_modes: 0,
            paid_modes: 0,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
