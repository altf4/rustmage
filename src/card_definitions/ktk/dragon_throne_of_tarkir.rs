pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::equip(generic(3)),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(2)),
            &[
                Instruction::RememberCount(AmountValue::SourcePower),
                Instruction::affect_group(
                    BattlefieldGroup::YOUR_OTHER_CREATURES,
                    BattlefieldGroupEffect::Modify {
                        power: 1,
                        toughness: 1,
                        amount: AmountValue::MovedCount,
                        keywords: Keywords::TRAMPLE,
                    },
                ),
            ],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentKeywords(Keywords::DEFENDER),
            StaticAbilityFragment::AttachmentActivation {
                ability: 1,
                tap_attachment: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};
