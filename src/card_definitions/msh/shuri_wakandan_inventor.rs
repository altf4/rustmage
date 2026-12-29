// Full frozen Oracle/direct Java, with CR115.3 allowing the same artifact in both groups.
const REDUCTION: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::Artifact,
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::CostReduction(REDUCTION)],
}];
const ARTIFACT: TargetSpec = TargetSpec::one(TargetRule::your_permanent(ARTIFACT_KIND));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: GROUPS,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            TargetPlan::Groups(&[ARTIFACT, ARTIFACT]),
            &[Instruction::BecomeCopy(InPlaceCopySpec {
                recipient_group: Some(0),
                blueprint_group: 1,
                overrides: crate::engine::CopyOverrides {
                    name: None,
                    legendary: Some(false),
                    kinds: None,
                    types: None,
                    keywords: Keywords::NONE,
                },
                add_kinds: 0,
                base: None,
                next_turn: false,
            })],
        )
    }],
    ..CardRules::EMPTY
};
