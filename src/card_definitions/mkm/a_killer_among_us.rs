use rustmage_core::engine::replacements::TokenGroupView;

const ATTACKING_TOKEN: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Filtered {
        base: &TargetRule::CREATURE,
        predicate: &TargetPredicate::Token,
    },
    predicate: &TargetPredicate::Attacking,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::CreateTokenBatch(&[
            TokenGroupView {
                token: Card(5254),
                amount: 1,
                tapped: false,
            },
            TokenGroupView {
                token: Card(5398),
                amount: 1,
                tapped: false,
            },
            TokenGroupView {
                token: Card(5324),
                amount: 1,
                tapped: false,
            },
        ]),
        Instruction::ChooseSecretCreatureType(&["Human", "Merfolk", "Goblin"]),
    ])],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::RevealChosenSecretCreatureType,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            one(ATTACKING_TOKEN),
            &[
                Instruction::IfTargetHasRevealedCreatureType { skip: 2 },
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 3),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::DEATHTOUCH,
                },
            ],
        )
    }],
    ..CardRules::EMPTY
};
