pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::PLAYER),
            TargetSpec::up_to(
                3,
                TargetRule::Grouped {
                    base: &TargetRule::graveyard(0, TargetRelation::Any),
                    constraint: TargetGroupConstraint::GraveyardOwnerOfPlayerGroup(0),
                },
            ),
        ]),
        &[
            Instruction::ShuffleGraveyardTargetsIntoPlayerLibrary {
                player_group: 0,
                cards_group: 1,
            },
            Instruction::draw(1),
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
