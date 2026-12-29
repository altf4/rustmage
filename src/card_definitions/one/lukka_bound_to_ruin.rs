pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::Compleated,
        )],
    }],
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Fixed([0, 0, 0, 1, 1, 0]),
                quality: &ManaQuality::restricted(ManaRestriction::CreatureSpellsOrActivations),
            })],
        ),
        ActivatedAbility::loyalty(
            -1,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card(6681), 1)],
        ),
        ActivatedAbility::loyalty(
            -4,
            TargetPlan::up_to(usize::MAX, TargetRule::CREATURE_OR_PLANESWALKER),
            &[Instruction::DamageDivided {
                total: AmountValue::GreatestCreaturePower(CreatureFilter::YOURS),
                remember_creatures: false,
            }],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        phyrexian_spell_symbols: &[PhyrexianSymbol::Hybrid {
            primary: ChoiceColor::Red,
            secondary: ChoiceColor::Green,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
