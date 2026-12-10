pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 7),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Creature,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Destroy target artifact or enchantment.",
                targets: one(object(16 | 32)),
                program: &[Instruction::Destroy],
            },
            SpellMode {
                text: "Look at the top five cards of your library. You may put a land card from among them onto the battlefield tapped. Put the rest on the bottom of your library in a random order.",
                targets: TargetPlan::NONE,
                program: &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
                    spec: LibrarySelectionSpec {
                        look: 5,
                        count: LibrarySelectionCount::Fixed(1),
                        filter: LibrarySelectionFilter::Kinds(2),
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
                program: &[Instruction::GainLife(PlayerSet::Controller, 4)],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
