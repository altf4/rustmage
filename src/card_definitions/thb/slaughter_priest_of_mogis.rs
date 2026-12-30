pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Sacrificed {
            filter: SacrificeFilter::ANY,
            own_turn: false,
        },
        &[Instruction::grow(Subject::Source, 2, 0)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::Sacrifice,
                    any: &[
                        CostMatch::OtherKinds(CREATURE_KIND),
                        CostMatch::Kinds(ENCHANTMENT_KIND),
                    ],
                },
                filter: SacrificeFilter {
                    kinds: CREATURE_KIND | ENCHANTMENT_KIND,
                    ..SacrificeFilter::ANY
                },
            }),
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::FIRST_STRIKE,
        }],
    )],
    ..CardRules::EMPTY
};
