pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            usize::MAX,
            TargetRule::Object(ObjectTarget {
                kinds: CREATURE_KIND,
                max_mana: 2,
                ..ObjectTarget::YOUR_GRAVEYARD
            }),
        ),
        &[
            Instruction::TargetsExactlyX,
            Instruction::all_targets(TargetMove::Battlefield(ReturnSpec::OWNER)),
        ],
    ),
    extras: &CardExtras {
        has_convoke: true,
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
