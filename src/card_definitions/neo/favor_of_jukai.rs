const BONUS: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::Attached,
    condition: None,
    power: None,
    toughness: None,
    bonus_power: 3,
    bonus_toughness: 3,
    keywords: Keywords::REACH,
    cannot_block_subtype: None,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::LiveKeywords(0, BONUS),
        StaticAbilityFragment::LiveBonus(0, BONUS),
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::ARTIFACT_OR_CREATURE)),
    aura: Some(AuraSpec {
        kinds: CREATURE_KIND | ARTIFACT_KIND,
        relation: CastRelation::Any,
    }),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                discard: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
            },
            one(TargetRule::CREATURE),
            &[
                Instruction::Grow {
                    subject: Subject::Targets,
                    amount: AmountValue::Fixed(1),
                    power: 3,
                    toughness: 3,
                },
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::REACH,
                },
            ],
        )
    }],
    static_groups: GROUPS,
    extras: &CardExtras {
        live_static_effects: &[BONUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
