pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            }),
            TargetSpec {
                min: 0,
                max: 3,
                rule: TargetRule::Grouped {
                    base: &TargetRule::Object {
                        zone: TargetZone::Graveyard,
                        kinds: 0,
                        relation: -1,
                        other: false,
                        nonland: false,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    },
                    constraint: TargetGroupConstraint::GraveyardOwnerOfPlayerGroup(0),
                },
            },
        ]),
        &[
            Instruction::ShuffleGraveyardTargetsIntoPlayerLibrary {
                player_group: 0,
                cards_group: 1,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::SelfEntersGraveyardFromLibrary,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ShuffleGraveyardIntoLibrary],
    }],
    ..CardRules::EMPTY
};
