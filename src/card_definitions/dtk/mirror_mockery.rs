pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::AttachedAttacks,
            &[
                Instruction::may(1),
                Instruction::CreateCopyTokenUntilEndOfCombat {
                    subject: Subject::Attached,
                    amount: 1,
                    ability: 1,
                },
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ExileDelayedBattlefieldObjects],
        ),
    ],
    ..CardRules::EMPTY
};
