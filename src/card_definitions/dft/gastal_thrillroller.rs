// Complete Oracle/XMage: temporary entry animation, ordinary Crew and finality on graveyard return.
const KEYS: Keywords = Keywords::HASTE.union(Keywords::TRAMPLE);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: KEYS,
    triggers: &[TriggeredAbility::enters(&[Instruction::animate(
        Subject::Source,
        &AnimationSpec {
            artifact: true,
            creature_types: AnimationCreatureTypes::Unchanged,
            base: None,
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        },
    )])],
    activated: &[
        ActivatedAbility::crew::<2>(),
        ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost::DISCARD),
                    ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red]))
                },
                &[Instruction::ReturnSource(
                    ReturnSpec::YOUR_CONTROL.with_counter(CounterKind::Finality, 1),
                )],
            )
        },
    ],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 4,
            toughness: 2,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
