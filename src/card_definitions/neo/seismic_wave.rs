pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Any),
            TargetSpec::one(TargetRule::Player {
                opponent_only: true,
            }),
        ]),
        &[Instruction::DamageTargetAndTargetPlayersCreatures {
            target_amount: 2,
            creature_amount: 1,
            excluded_kinds: 16,
        }],
    ),
    ..CardRules::EMPTY
};
