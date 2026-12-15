const fn loyalty(change: i32, program: &'static [Instruction]) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(change),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program,
        sorcery: true,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::LookAtLibraryTop],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CastCreatureFromLibraryTop],
        },
    ],
    activated: &[
        loyalty(
            1,
            &[
                Instruction::CreateTokensScaledRememberEntrants {
                    token: Card::from_catalogue_id(5271),
                    amount: AmountValue::Fixed(1),
                    tapped: false,
                },
                Instruction::ChooseCounterKindForEachRememberedEntrant(&[
                    CounterKind::Reach,
                    CounterKind::Vigilance,
                    CounterKind::Trample,
                ]),
            ],
        ),
        loyalty(-2, &[Instruction::DelayNextCreatureSpell { ability: 0 }]),
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedSpellCastCreature,
        targets: TargetPlan::NONE,
        program: &[Instruction::SearchCreatureBelowCastManaValue],
    }],
    ..CardRules::EMPTY
};
