pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PlayerDamaged {
            subject: DamageSubject::YOUR_CREATURES,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        &[Instruction::may(1), Instruction::draw(1)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost {
            generic: 3,
            colored: [0, 0, 0, 0, 0, 1],
        }),
        one(TargetRule::CREATURE),
        &[Instruction::cannot_be_blocked(Subject::Targets)],
    )],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
