// Direct typed behavior from full pinned Oracle and XMage sources.
const GRANT: KeywordGrant =
    KeywordGrant::source(Keywords::CANT_BE_BLOCKED).when(StatValue::ArtifactEnteredThisTurn);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::StaticRuleGrant(GRANT)],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue]))
        },
        one(TargetRule::SpellTargetsPermanent {
            controller: CastRelation::You,
            kinds: CREATURE_KIND | ARTIFACT_KIND,
        }),
        &[Instruction::Counter],
    )],
    ..CardRules::EMPTY
};
