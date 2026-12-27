use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    const WAND: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            origin: ActivationOrigin::Battlefield,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
                opponent_only: true,
            })),
            program: &[Instruction::ExileTargetLibraryUntilInstantSorceryCastAndBottom],
            guard: ActivationGuard::Always,
            exhaust: false,
            cycling: false,
            sorcery: false,
            once_per_turn: false,
        }],
        ..CardRules::EMPTY
    };
    for play in [true, false] {
        let mut trial = Deal::new(&["Arcane Signet"])
            .rules("Arcane Signet", &WAND)
            .other_top(&["Island", "Grizzly Bears", "Opt", "Shock"])
            .start(audit);
        trial.resolve("Arcane Signet");
        trial.announce_ability("Arcane Signet", 0);
        trial.act(Action::ChooseTarget {
            target: Target::Player(P1),
        });
        trial.finish_payment();
        trial.pass();
        assert_eq!(trial.kind(), K::ResolutionCasts);
        let hit = trial.id("Opt");
        let deeper = trial.game().state.players[P1.index()]
            .library
            .iter()
            .copied()
            .find(|&id| trial.game().object_view(id).card == named("Shock"))
            .expect("the deeper spell is still in P1's library");
        for viewer in [P0, P1] {
            let view = trial.game().observe(viewer);
            assert!(view.objects.iter().any(|object| {
                object.id == hit && object.zone == Zone::Exile && object.owner == P1
            }));
            assert!(view.objects.iter().all(|object| object.id != deeper));
        }
        if play {
            trial.act(Action::CastExiledDuringResolution {
                object: trial.game().object_ref(hit),
                face: CastFace::Normal,
            });
            trial.finish_payment();
            if trial.kind() == K::ResolutionCasts {
                trial.act(Action::FinishResolutionCasts);
            }
            assert_eq!(trial.game().object_view(hit).zone, Zone::Stack);
        } else {
            trial.act(Action::FinishResolutionCasts);
            assert_eq!(trial.game().object_view(hit).zone, Zone::Library);
        }
    }
}
