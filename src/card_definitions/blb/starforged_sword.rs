const EQUIP_TARGET: TargetPlan = one(TargetRule::YOUR_CREATURE);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(TriggerCondition::SelfGiftEnters, &[Instruction::GiveGift]),
        TriggeredAbility {
            condition: TriggerCondition::SelfGiftEnters,
            targets: EQUIP_TARGET,
            program: &[Instruction::AttachSource],
        },
    ],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(generic(3)),
            EQUIP_TARGET,
            &[Instruction::Equip(EquipMode::Standard)],
        )
    }],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(3, 3),
            StaticAbilityFragment::RemoveAttachedKeywords(Keywords::FLYING),
        ],
    }],
    extras: &CardExtras {
        gift: Some(GiftSpec {
            kind: GiftKind::TappedFish,
            token: Some(Card(5317)),
            promised_targets: TargetPlan::NONE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
