pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OnlyBlockedByCreaturesOfSubtype(
            "Spirit",
        )],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTargeted {
            relation: CastRelation::Any,
            spells_only: true,
        },
        &[Instruction::SacrificeSource],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue])),
        one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        &[Instruction::OnlyBlockedBySubtypeThisTurn {
            subject: Subject::Targets,
            subtype: "Spirit",
        }],
    )],
    ..CardRules::EMPTY
};
