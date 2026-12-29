pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfGiftEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::GiveGift],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfGiftEnters,
            targets: one(TargetRule::opposing_permanent(
                ARTIFACT_KIND | ENCHANTMENT_KIND,
            )),
            program: &[Instruction::DESTROY],
        },
    ],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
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
