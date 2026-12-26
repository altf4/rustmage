pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OpponentTargetsControllerOrPermanents,
        targets: TargetPlan::NONE,
        program: &[Instruction::DamagePlayers(PlayerSet::EventPlayer, 2)],
    }],
    extras: &CardExtras {
        opening_hand_battlefield: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
