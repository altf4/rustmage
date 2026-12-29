// Complete typed behavior from the pinned Oracle and XMage implementation.
const OTHER_CREATURE: SacrificeFilter = SacrificeFilter::OTHER_CREATURE;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Sacrificed {
            filter: OTHER_CREATURE,
            own_turn: false,
        },
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::ExileTopLibrary {
            players: PlayerSet::Targeted,
            amount: AmountValue::SacrificeEventManaValue,
            result: LibraryExile::Grant(ExileGrant {
                payment: ExilePayment::AnyType,
                ..ExileGrant::play(ExileWindow::UntilNextEndStep)
            }),
        }],
    }],
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(OTHER_CREATURE)),
                ..ActivationCost::ZERO
            },
            &[
                Instruction::GrantKeywords {
                    subject: Subject::Source,
                    keywords: Keywords::INDESTRUCTIBLE,
                },
                Instruction::Tap(Subject::Source),
            ],
        )
    }],
    ..CardRules::EMPTY
};
