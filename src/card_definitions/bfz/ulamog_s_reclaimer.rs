pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::in_your_graveyard(INSTANT_KIND | SORCERY_KIND)),
        program: &[
            Instruction::MayProcessExiled { amount: 1, skip: 1 },
            Instruction::RETURN_TO_HAND,
        ],
    }],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
