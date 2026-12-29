const BONUS: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::Attached,
    condition: None,
    power: None,
    toughness: None,
    bonus_power: 1,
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
        StaticAbilityFragment::attached_mana(
            CREATURE_KIND,
            ManaProduction::Fixed([0, 0, 0, 0, 2, 0]),
        ),
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::ARTIFACT_OR_CREATURE)),
    aura: Some(AuraSpec {
        kinds: CREATURE_KIND | ARTIFACT_KIND,
        relation: CastRelation::Any,
    }),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            colored: [0, 0, 0, 0, 1, 0],
            discard: true,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::Always,
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(7500), 1)],
    }],
    static_groups: GROUPS,
    extras: &CardExtras {
        live_static_effects: &[BONUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
