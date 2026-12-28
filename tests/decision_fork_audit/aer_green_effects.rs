use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    const AID: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::RememberAnyPermanents,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        kinds: 1,
                        artifact_enchantment_or_token: false,
                        keywords: Keywords::NONE,
                        source_only: false,
                        nonland: false,
                        other: false,
                        tokens: None,
                        subtype: None,
                    },
                    amount: 1,
                    optional_skip: None,
                },
                Instruction::PreventCombatDamageFromRememberedPermanents,
            ],
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        }],
        ..CardRules::EMPTY
    };

    let mut t = Deal::new(&["Mind Stone", "Grizzly Bears", "Hill Giant"])
        .rules("Mind Stone", &AID)
        .start(audit);
    t.resolve("Grizzly Bears");
    t.resolve("Hill Giant");
    t.resolve("Mind Stone");
    t.activate("Mind Stone", 0);
    t.pass();
    assert_eq!(t.kind(), K::EffectChoice);
    let dealer = t.game().object_ref(t.id("Grizzly Bears"));
    let choice = t.game().observe(P0).effect_choice.unwrap();
    assert_eq!(choice.candidates.len(), 2);
    assert!(!choice.optional);
    t.act(Action::ChooseEffectObject { object: dealer });
}
