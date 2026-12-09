pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourceConditionalKeywords {
            condition: StatValue::SourceEnteredThisTurn,
            keywords: Keywords::HEXPROOF,
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCombatDamageCohort("Dragon"),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::SelectLibraryTo(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 0,
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Any,
                    optional: false,
                    reveal: false,
                    remainder: LibraryRemainder::BottomAny,
                },
                look: LibraryLook::Fixed(3),
                destination: LibraryPickDestination::Hand,
                public: false,
                maximum_mana_value: None,
            }),
            Instruction::MayReturnCombatDamageContributor,
        ],
    }],
    ..CardRules::EMPTY
};
