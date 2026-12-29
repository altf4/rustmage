const BONUS: Stats = Stats {
    power: 2,
    toughness: 0,
};
const EQUIP: ActivatedAbility = ActivatedAbility::equip(generic(1));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::AttachmentStats(BONUS)],
    }],
    activated: &[
        EQUIP,
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ExileControlledOrGraveyard,
                    filter: SacrificeFilter {
                        kinds: ARTIFACT_KIND,
                        ..SacrificeFilter::OTHER_CREATURE
                    },
                }),
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Red; 2]))
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnCraftedSourceTransformed],
            ..EQUIP
        },
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
