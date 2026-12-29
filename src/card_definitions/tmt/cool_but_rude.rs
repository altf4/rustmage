// Direct typed class abilities; level-three trigger fires only on a genuine level change.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YouAttack,
            &Instruction::may_discard_to_draw(1, 1),
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::When {
                guard: StepGuard::ClassLevelAtLeast(2),
                event: &TriggerCondition::Discarded {
                    relation: CastRelation::You,
                    one_or_more: false,
                },
            },
            &[Instruction::damage_players(PlayerSet::Opponent, 2)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::BecomesClassLevel(3),
            &[
                Instruction::search_required(SearchSpec {
                    filter: SearchFilter::Any,
                    maximum: 1,
                    destination: SearchDestination::Hand,
                    tapped: false,
                    reveal: false,
                }),
                Instruction::DiscardRandom(PlayerSet::Controller, 1),
            ],
        ),
    ],
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(1),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
                &[Instruction::GainClassLevel(2)],
            )
        },
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(2),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
                &[Instruction::GainClassLevel(3)],
            )
        },
    ],
    ..CardRules::EMPTY
};
