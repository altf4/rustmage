use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    revealed_exact_library_play(audit);
    resolved_entry_replacement_source(audit);
    inclusive_entry_replacement_orders_a_token_copy(audit);
    private_hand_artifact_deployment(audit);
    creature_blueprint_chosen_as_aura_enters(audit);
}

fn revealed_exact_library_play(audit: &mut Audit) {
    const REVEAL: CardRules = spell(&[Instruction::RevealLibraryTopPlayFreeElseExile]);
    for play in [false, true] {
        let mut t = Deal::new(&["Opt"])
            .rules("Opt", &REVEAL)
            .top(&["Island", "Mountain"])
            .start(audit);
        t.resolve("Opt");
        assert_eq!(t.kind(), K::ResolutionCasts);
        let card = t.game().observe(P0).library_cast_look.unwrap().cards[0].id;
        let revealed = t.game().observe(P1).library_cast_look.unwrap();
        assert!(revealed.public);
        assert_eq!(revealed.cards[0].reference, t.game().object_ref(card));
        if play {
            t.act(Action::PlayLand { card });
            assert_eq!(t.game().object_view(card).zone, Zone::Battlefield);
        } else {
            t.act(Action::FinishResolutionCasts);
            assert_eq!(t.game().object_view(card).zone, Zone::Exile);
        }
    }
}

fn resolved_entry_replacement_source(audit: &mut Audit) {
    const REPLACE: CardRules = CardRules {
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            origin: ActivationOrigin::Battlefield,
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileUncastCreatureEntriesUntilCleanup],
            guard: ActivationGuard::Always,
            exhaust: false,
            cycling: false,
            sorcery: false,
            once_per_turn: false,
        }],
        ..opener(1, 1)
    };
    const RETURN: CardRules = spell(&[
        Instruction::mill(PlayerSet::Controller, 1),
        Instruction::ReturnOwnedGraveyardPermanentsOfKinds(1),
    ]);
    let mut t = Deal::new(&["Grizzly Bears", "Bear Cub", "Opt"])
        .rules("Grizzly Bears", &REPLACE)
        .rules("Opt", &RETURN)
        .top(&["Famished Worldsire"])
        .start(audit);
    t.land("Forest");
    t.resolve("Bear Cub");
    let source = t.game().object_ref(t.id("Grizzly Bears"));
    t.activate("Grizzly Bears", 0);
    t.pass();
    assert_eq!(
        t.game().observe(P1).uncast_creature_entry_exile,
        Some(source)
    );
    t.resolve("Opt");
    let devour = t.id("Famished Worldsire");
    if t.kind() == K::EntryReplacementEntrant {
        t.act(Action::ChooseEntryReplacementEntrant {
            object: t.game().object_ref(devour),
        });
    }
    assert_eq!(t.kind(), K::EntryReplacement);
    t.pick(|action| {
        matches!(action, Action::ChooseEntryReplacement { source: provider, intrinsic: false }
            if *provider == source)
    });
    assert_eq!(t.game().object_view(devour).zone, Zone::Exile);
}

fn inclusive_entry_replacement_orders_a_token_copy(audit: &mut Audit) {
    const REPLACE: CardRules =
        spell(&[Instruction::ExileUncastCreatureEntriesIncludingTokensUntilCleanup]);
    const DEVOURER: CardRules = CardRules {
        extras: &CardExtras {
            opening_hand_battlefield: true,
            devour: Some(DevourSpec {
                kinds: CREATURE_KIND,
                counters_per_permanent: 1,
            }),
            ..CardExtras::EMPTY
        },
        ..opener(2, 2)
    };
    let mut t = Deal::new(&["Opt", "Grizzly Bears", "Quasiduplicate"])
        .rules("Opt", &REPLACE)
        .rules("Grizzly Bears", &DEVOURER)
        .start(audit);
    t.resolve("Opt");
    let source = t
        .game()
        .observe(P0)
        .uncast_creature_token_entry_exile
        .unwrap();
    t.cast("Quasiduplicate", Some(t.target("Grizzly Bears")));
    t.pass();
    assert_eq!(t.kind(), K::EntryReplacement);
    for viewer in [P0, P1] {
        let order = t.game().observe(viewer).entry_replacement_order.unwrap();
        assert!(
            order
                .effects
                .iter()
                .any(|effect| effect.source == source && !effect.intrinsic)
        );
    }
    t.pick(|action| {
        matches!(action, Action::ChooseEntryReplacement { source: provider, intrinsic: false }
            if *provider == source)
    });
    assert!(
        !t.game()
            .observe(P0)
            .objects
            .iter()
            .any(|object| { object.zone == Zone::Battlefield && object.is_token() })
    );
    assert_eq!(
        t.game().object_view(t.id("Grizzly Bears")).zone,
        Zone::Battlefield
    );
}

fn private_hand_artifact_deployment(audit: &mut Audit) {
    const DEPLOY: CardRules = spell(&[Instruction::DeployHandFaceDownArtifacts]);
    let mut t = Deal::new(&["Opt", "Shock", "Bear Cub"])
        .rules("Opt", &DEPLOY)
        .start(audit);
    t.resolve("Opt");
    let shock = t.game().object_ref(t.id("Shock"));
    let creature = t.game().object_ref(t.id("Bear Cub"));
    for object in [shock, creature] {
        assert_eq!(
            t.game().observe(P0).hand_choice.unwrap().kind,
            HandChoiceKind::DeployFaceDownArtifacts
        );
        assert!(t.game().observe(P1).hand_choice.is_none());
        t.act(Action::ChooseHandCard {
            object: Some(object),
        });
    }
    t.act(Action::ChooseHandCard { object: None });
    let public = t.game().observe(P1).face_down_permanents;
    assert_eq!(public.len(), 2);
    assert!(public.iter().all(|row| row.underlying.is_none()));
}

fn creature_blueprint_chosen_as_aura_enters(audit: &mut Audit) {
    const COPY_AURA: CardRules = CardRules {
        effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE))),
        aura: Some(AuraSpec::YOUR_CREATURE),
        extras: &CardExtras {
            entry_choice: Some(EntryChoiceKind::CopyCreatureForAttachment),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    const DONOR: CardRules = opener(3, 4);
    let mut t = Deal::new(&["Combat Research", "Bear Cub", "Hill Giant"])
        .rules("Combat Research", &COPY_AURA)
        .rules("Hill Giant", &DONOR)
        .start(audit);
    t.resolve("Bear Cub");
    assert_eq!(
        t.game().object_view(t.id("Hill Giant")).zone,
        Zone::Battlefield
    );
    let host = t.id("Bear Cub");
    let donor = t.game().object_ref(t.id("Hill Giant"));
    let aura = t.id("Combat Research");
    t.cast("Combat Research", Some(Target::Card(host)));
    t.pass();
    assert_eq!(t.kind(), K::EntryValue);
    t.act(Action::ChooseEntryValue {
        value: EntryChoiceValue::Object(donor),
    });
    assert_eq!(t.game().object_view(host).card, Card::HillGiant);
    assert_eq!(
        t.game().object_view(aura).attached_to,
        Some(t.game().object_ref(host))
    );
}
