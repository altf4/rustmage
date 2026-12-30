// Direct typed behavior from the complete pinned Oracle and XMage sources.
const RESTRICTION: CombatRestriction = CombatRestriction {
    subject: Subject::Attached,
    attack: true,
    block: true,
    unless: None,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::CombatRestriction(RESTRICTION)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: GROUPS,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::BlightCost(1),
                filter: SacrificeFilter::CREATURE,
            }),
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White]))
        },
        &[Instruction::ExileAttached],
    )],
    ..CardRules::EMPTY
};
