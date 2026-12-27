pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::creature_you_control()),
            TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            }),
        ]),
        &[Instruction::CreaturePowerDamageAny {
            source: 0,
            recipient: 1,
        }],
    ),
    extras: &CardExtras {
        jump_start: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
