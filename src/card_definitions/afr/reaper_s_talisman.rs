pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::EquippedAttacks,
            &[Instruction::GrantKeywords {
                subject: Subject::Attached,
                keywords: Keywords::DEATHTOUCH,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::EquippedAttacksAlone,
            &[
                Instruction::LoseLife(PlayerSet::EventPlayer, AmountValue::Fixed(2)),
                Instruction::gain_life(2),
            ],
        ),
    ],
    activated: &[ActivatedAbility::equip(generic(2))],

    ..CardRules::EMPTY
};
