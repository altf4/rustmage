pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility::untargeted(TriggerCondition::SelfGiftEnters, &[Instruction::GiveGift]),
        TriggeredAbility {
            condition: TriggerCondition::SelfGiftEnters,
            targets: one(TargetRule::opposing_permanent(
                ARTIFACT_KIND | ENCHANTMENT_KIND,
            )),
            program: &[Instruction::DESTROY],
        },
    ],
    keywords: Keywords::REACH,
    extras: &CardExtras {
        gift: {
            const SPEC: GiftSpec = GiftSpec {
                kind: GiftKind::Card,
                token: None,
                promised_targets: TargetPlan::NONE,
            };
            Some(SPEC)
        },
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
