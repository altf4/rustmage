pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::OtherSubtypeEntersYou("Elf")),
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(5310),
            amount: 1,
            tapped: false,
        }],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            mana_component: true,
            generic: 5,
            colored: [0, 0, 0, 0, 2, 0],
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::BoostControlledPermanents {
            filter: ControlledPermanentFilter {
                subtype: Some("Elf"),
                ..ControlledPermanentFilter::ANY
            },
            stats: Stats {
                power: 2,
                toughness: 2,
            },
            keywords: Keywords::DEATHTOUCH,
        }],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
    }],
    ..CardRules::EMPTY
};
