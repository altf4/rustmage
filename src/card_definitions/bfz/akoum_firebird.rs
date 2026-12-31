pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttacksEachCombat],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::LANDFALL,
        },
        &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost::with_symbols(
                    4,
                    &[ChoiceColor::Red; 2],
                ))],
                2,
            ),
            Instruction::If {
                guard: StepGuard::SourceInYourGraveyard,
                skip: 1,
            },
            Instruction::ReturnSource(ReturnSpec::OWNER),
        ],
    )],
    ..CardRules::EMPTY
};
