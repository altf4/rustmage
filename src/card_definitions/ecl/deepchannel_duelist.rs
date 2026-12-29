// Direct typed behavior; full Oracle and pinned XMage dependencies reviewed.
const LORD: StaticModifier = StaticModifier {
    own_turn: false,
    requires_life_gain: false,
    filter: CreatureFilter {
        subtype: Some("Merfolk"),
        ..CreatureFilter::OTHER_YOURS
    },
    stats: Stats {
        power: 1,
        toughness: 1,
    },
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::StaticModifier(LORD)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::your_permanent(0),
            predicate: &TargetPredicate::Subtype("Merfolk"),
        }),
        program: &[Instruction::Untap],
    }],
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
