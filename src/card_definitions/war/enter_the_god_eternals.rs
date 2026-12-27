pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Creature),
            TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            }),
        ]),
        &[
            Instruction::DamageRememberCreatures(4),
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::DamageDealtThisWay),
            Instruction::SelectGroup(1),
            Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(4)),
            Instruction::EnsureArmy {
                player: PlayerSet::Controller,
                token: Card::from_catalogue_id(11159),
            },
            Instruction::Amass {
                player: PlayerSet::Controller,
                amount: AmountValue::Fixed(4),
                subtype: &["Zombie"],
                remember: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
