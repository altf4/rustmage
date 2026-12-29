pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(3, TargetRule::in_your_graveyard(0)),
        program: &[
            Instruction::MayPlayer {
                player: PlayerSet::Controller,
                skip: 1,
            },
            Instruction::ShuffleGraveyardTargetsIntoControllerLibrary { cards_group: 0 },
        ],
    }],
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileSelfInsteadOfGraveyard),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
