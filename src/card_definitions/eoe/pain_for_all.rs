// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::YOUR_CREATURE)),
    aura: Some(AuraSpec::YOUR_CREATURE),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Any,
                predicate: &TargetPredicate::OtherThanAuraAttachment,
            }),
            program: &[Instruction::DamageByObject {
                actor: DamageActor::AttachedPower,
                players: None,
            }],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::AttachedCreatureDamaged,
            &[Instruction::DamageByObject {
                actor: DamageActor::Event(AmountValue::DamageReceivedAmount),
                players: Some(PlayerSet::Opponent),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
