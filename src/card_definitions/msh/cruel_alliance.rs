// Teamwork expands the target restriction when the cost is declared.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND,
            max_mana: 3,
            ..ObjectTarget::ANY
        })),
        &[
            Instruction::EXILE,
            Instruction::IfTeamwork { skip: 1 },
            Instruction::gain_life(3),
        ],
    ),
    extras: &CardExtras {
        teamwork: Some(TeamworkSpec {
            minimum: 2,
            paid_targets: Some(one(TargetRule::CREATURE)),
            normal_modes: 0,
            paid_modes: 0,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
