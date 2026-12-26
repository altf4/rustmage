pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            }),
            TargetSpec {
                min: 0,
                max: usize::MAX,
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
        program: &[Instruction::ShuffleGraveyardTargetsIntoPlayerLibrary {
            player_group: 0,
            cards_group: 1,
        }],
    }],
    ..CardRules::EMPTY
};
