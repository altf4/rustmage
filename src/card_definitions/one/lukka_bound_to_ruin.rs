const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::loyalty(0), &[])
};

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
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Fixed([0, 0, 0, 1, 1, 0]),
                quality: &ManaQuality::restricted(ManaRestriction::CreatureSpellsOrActivations),
            })],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-1),
            program: &[Instruction::create_tokens(Card(6681), 1)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-4),
            targets: TargetPlan::up_to(usize::MAX, TargetRule::CREATURE_OR_PLANESWALKER),
            program: &[Instruction::DamageDivided {
                total: AmountValue::GreatestCreaturePower(CreatureFilter::YOURS),
                remember_creatures: false,
            }],
            ..LOYALTY
        },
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
