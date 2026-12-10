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
            keywords: Keywords::NONE,
            source_only: false,
            kinds: 0,
            nonland: false,
            other: false,
            tokens: None,
            artifact_enchantment_or_token: false,
            subtype: Some("Saproling"),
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
        program: &[Instruction::CreateTokens {
            token: Card(6979),
            amount: 1,
            tapped: false,
        }],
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
