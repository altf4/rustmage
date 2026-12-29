// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::SourceCounterCreature {
            own_turn: false,
            kind: CounterKind::Fire,
            minimum: 3,
            form: SourceCreatureForm::ArtifactCreature,
            subtypes: &[],
            keywords: Keywords::NONE,
        }],
    }],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(1)),
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Fire,
                1,
            )],
        ),
        ActivatedAbility::crew::<3>(),
    ],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 4,
            toughness: 3,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
