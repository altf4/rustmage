pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: TargetPlan::up_to(
            1,
            TargetRule::Filtered {
                base: &TargetRule::your_permanent(0),
                predicate: &TargetPredicate::Subtype("Room"),
            },
        ),
        program: &[Instruction::ChooseRoomDoor {
            selection: crate::engine::RoomSelection::Target,
            operation: crate::engine::RoomOperation::Unlock,
        }],
    }],
    ..CardRules::EMPTY
};
