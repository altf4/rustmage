pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 7),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Creature,
            ordinal: None,
        },
        &[Instruction::modal(&[
            SpellMode {
                text: "Destroy target artifact or enchantment.",
                targets: one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
                program: &[Instruction::DESTROY],
            },
            SpellMode::untargeted(
                "Look at the top five cards of your library. You may put a land card from among them onto the battlefield tapped. Put the rest on the bottom of your library in a random order.",
                &[Instruction::SelectLibrary(LibrarySelectionEffect {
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
            ),
            SpellMode::untargeted("You gain 4 life.", &[Instruction::gain_life(4)]),
        ])],
    )],
    ..CardRules::EMPTY
};
