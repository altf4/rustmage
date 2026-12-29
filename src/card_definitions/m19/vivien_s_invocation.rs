pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibraryThenReflexiveEntry {
            effect: LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::Fixed(7),
                destination: LibraryPickDestination::Battlefield,
                public: false,
                maximum_mana_value: None,
            },
            ability: 0,
            kinds: CREATURE_KIND,
        }],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::DamageByObject {
            actor: DamageActor::EventPower,
            players: None,
        }],
    }],
    ..CardRules::EMPTY
};
