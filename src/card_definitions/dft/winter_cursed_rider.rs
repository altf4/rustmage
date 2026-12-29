// A distinct granted Ward template; declared nonmana X is shared by one signed group event.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::ConditionalWard {
        condition: StatValue::Fixed(1),
        filter: CountFilter::controlled(ARTIFACT_KIND),
        ability: 1,
    }],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    static_groups: GROUPS,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Ward,
            &[Instruction::ward_costs(&[ResolutionCost::life(
                AmountValue::Fixed(2),
            )])],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::Ward),
            &[Instruction::ward_costs(&[ResolutionCost::life(
                AmountValue::Fixed(2),
            )])],
        ),
    ],
    activated: &[ActivatedAbility {
        exhaust: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ExileGraveyardRange { minimum: 0 },
                    filter: SacrificeFilter::ARTIFACT,
                }),
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::Blue, ChoiceColor::Black],
                ))
            },
            &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::CREATURES,
                predicates: &[
                    TargetPredicate::OtherThanSource,
                    TargetPredicate::WithoutKinds(ARTIFACT_KIND),
                ],
                effect: BattlefieldGroupEffect::Modify {
                    power: -1,
                    toughness: -1,
                    amount: AmountValue::PaidAdditionalCostSelectionCount,
                    keywords: Keywords::NONE,
                },
            }],
        )
    }],
    extras: &CardExtras {
        exhaust_mask: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
