pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::VIGILANCE,
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OpposingSourceDamagesYouOrControlledPermanent,
        &[
            Instruction::MayPayCostsFor {
                players: PlayerSet::EventPlayer,
                costs: &[ResolutionCost {
                    mana: generic(1),
                    ..ResolutionCost::FREE
                }],
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::LoseLife(PlayerSet::EventPlayer, AmountValue::Fixed(2)),
        ],
    )],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::SacrificePermanents(3),
                    filter: SacrificeFilter::OTHER_CREATURE,
                }),
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White]))
            },
            &[Instruction::ExileBattlefieldSourceReturn {
                transformed: true,
                under_owner: true,
            }],
        )
    }],
    ..CardRules::EMPTY
};
