// Complete Oracle behavior; all reveal/entry continuation uses the shared library frame.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::BattlefieldDeparture(
            DepartureRule {
                nontoken: true,
                ..DepartureRule::YOUR_CREATURE_DIES
            },
        )),
        targets: TargetPlan::NONE,
        program: &[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Kinds(1),
                optional: false,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::UntilKinds(1),
            destination: LibraryPickDestination::BattlefieldIfManaValueAtMostElseHand(
                AmountValue::Stat(StatValue::CONTROLLER_LANDS),
            ),
            public: true,
            maximum_mana_value: None,
        })],
    }],
    ..CardRules::EMPTY
};
