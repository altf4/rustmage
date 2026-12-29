pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 7),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Creature,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Destroy target artifact or enchantment.",
                targets: one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
                program: &[Instruction::DESTROY],
            },
            SpellMode {
                text: "Look at the top five cards of your library. You may put a land card from among them onto the battlefield tapped. Put the rest on the bottom of your library in a random order.",
                targets: TargetPlan::NONE,
                program: &[Instruction::SelectLibrary(LibrarySelectionEffect {
                    spec: LibrarySelectionSpec {
                        count: LibrarySelectionCount::Fixed(1),
                        filter: LibrarySelectionFilter::Kinds(LAND_KIND),
                        optional: true,
                        reveal: false,
                        remainder: LibraryRemainder::BottomRandom,
                    },
                    look: LibraryLook::Fixed(5),
                    destination: LibraryPickDestination::BattlefieldTapped,
                    public: false,
                    maximum_mana_value: None,
                })],
            },
            SpellMode {
                text: "You gain 4 life.",
                targets: TargetPlan::NONE,
                program: &[Instruction::gain_life(4)],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
