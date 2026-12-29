pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        battle_defense: 5,
        ..CardExtras::TRANSFORMING
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::in_your_graveyard(
            PERMANENT_KINDS & !BATTLE_KIND,
        )),
        program: &[Instruction::return_targets(ReturnSpec::OWNER)],
    }],
    ..CardRules::EMPTY
};
