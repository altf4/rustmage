pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::FilteredEntersBatchYou {
            predicate: EntryPredicate::SourceOr(&EntryPredicate::subtypes(&["Vampire"])),
            other: false,
        }),
        &[Instruction::create_tokens(Card::from_catalogue_id(5346), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::Sacrifice,
                    any: &[
                        CostMatch::OtherKinds(CREATURE_KIND),
                        CostMatch::TokenWithSubtype("Blood"),
                    ],
                },
                filter: SacrificeFilter::ANY,
            }),
            ..ActivationCost::mana(generic(2))
        },
        &[
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
            Instruction::gain_life(2),
        ],
    )],
    ..CardRules::EMPTY
};
