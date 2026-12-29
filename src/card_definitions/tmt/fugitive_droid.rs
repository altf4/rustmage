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
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            colored: [0, 1, 0, 0, 0, 0],
            generic: 0,
            alternatives: &[],
            additional: None,
            mana_component: true,
            tap: false,
            sacrifice: true,
            exile_self: false,
            discard: false,
            life: 0,
            remove: None,
            loyalty: None,
        },
        targets: one(TargetRule::SpellTargetsPermanent {
            controller: CastRelation::You,
            kinds: CREATURE_KIND | ARTIFACT_KIND,
        }),
        program: &[Instruction::Counter],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
