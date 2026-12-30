// Complete Oracle and pinned XMage behavior; the power restriction is targeting only.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::AttachmentKeywords(Keywords::FLYING),
        StaticAbilityFragment::attachment_stats(2, 2),
    ],
}];
const HYBRID: &[ManaCost] = &[
    ManaCost::with_symbols(2, &[ChoiceColor::White, ChoiceColor::Blue]),
    ManaCost::with_symbols(2, &[ChoiceColor::White; 2]),
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: GROUPS,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                alternatives: HYBRID,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue; 2]))
            },
            one(TargetRule::Filtered {
                base: &TargetRule::YOUR_CREATURE,
                predicate: &TargetPredicate::PowerAtMost(1),
            }),
            &[Instruction::ReturnSourceAuraAttached],
        )
    }],
    extras: &CardExtras {
        cost_alternatives: HYBRID,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
