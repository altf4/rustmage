pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Any),
            TargetSpec::one(TargetRule::Player {
                opponent_only: true,
            }),
        ]),
        &[Instruction::DamageTargetAndPermanents {
            target_group: 0,
            player_group: 1,
            target_amount: 2,
            permanent_amount: 1,
            kinds: 1,
            excluded_kinds: 16,
        }],
    ),
    ..CardRules::EMPTY
};
