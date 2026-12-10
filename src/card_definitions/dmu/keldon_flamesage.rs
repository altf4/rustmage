pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::EnlistBonus,
            targets: TargetPlan::NONE,
            program: &[Instruction::ResolveEnlistBonus],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::SelectLibraryToExileRemember(LibrarySelectionEffect {
                    spec: LibrarySelectionSpec {
                        look: 0,
                        count: LibrarySelectionCount::Fixed(1),
                        filter: LibrarySelectionFilter::Kinds(4 | 8),
                        optional: true,
                        reveal: false,
                        remainder: LibraryRemainder::BottomRandom,
                    },
                    look: LibraryLook::Amount(AmountValue::SourcePower),
                    destination: LibraryPickDestination::Exile,
                    public: false,
                    maximum_mana_value: Some(AmountValue::SourcePower),
                }),
                Instruction::CastRememberedExileFree,
            ],
        },
    ],
    ..CardRules::EMPTY
};
