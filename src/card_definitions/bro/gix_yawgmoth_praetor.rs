pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Creatures {
                filter: CreatureFilter::ANY,
                qualification: DamageQualification::Any,
            },
            combat_only: true,
            opponent_only: true,
            one_or_more: false,
        },
        &[
            Instruction::MayPayLife {
                payer: LifePayer::DamageDealer,
                amount: AmountValue::Fixed(1),
                skip: 1,
            },
            Instruction::Draw(PlayerSet::EventPlayer, AmountValue::Fixed(1)),
        ],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::DiscardXCards(None),
                filter: SacrificeFilter::ANY,
            }),
            ..ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Black; 3]))
        },
        one(TargetRule::OPPONENT),
        &[Instruction::ExileTargetTopPlayFree(AmountValue::ChosenX)],
    )],
    ..CardRules::EMPTY
};
