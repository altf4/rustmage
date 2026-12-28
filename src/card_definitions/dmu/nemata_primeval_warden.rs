const ABILITY: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    targets: TargetPlan::NONE,
    program: &[],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};

const fn saprolings(amount: u32) -> AdditionalCost {
    AdditionalCost {
        kind: EffectChoiceKind::SacrificePermanents(amount),
        filter: SacrificeFilter {
            subtype: Some("Saproling"),
            ..SacrificeFilter::ANY
        },
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::REACH,
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileOpposingCreatureDeath { ability: 0 }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(6979), 1)],
    }],
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 0, 0, 0, 1, 0],
                mana_component: true,
                additional: Some(saprolings(1)),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::Grow {
                subject: Subject::Source,
                power: 2,
                toughness: 2,
            }],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 0, 1, 0, 0, 0],
                generic: 1,
                mana_component: true,
                additional: Some(saprolings(2)),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
