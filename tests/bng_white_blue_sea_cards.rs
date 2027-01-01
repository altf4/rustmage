use crate::{forks::branch, support::*};
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn begin(g: &mut Game) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
}
fn attack(g: &mut Game, card: CardId) {
    begin(g);
    act(g, Action::Attack { card });
    act(g, Action::FinishAttackers);
    passes(g);
}

#[test]
fn serpent_pays_a_return_each_attack_and_can_decline_to_attack() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Floodtide Serpent", Zone::Battlefield);
    let foe = put(&mut g, Q, "Leyline of the Void", Zone::Battlefield);
    begin(&mut g);
    reject(&mut g, Action::Attack { card });
    let borrowed = put(&mut g, Q, "Leyline of Anticipation", Zone::Battlefield);
    g.state.objects[borrowed as usize].controller = P;
    assert!(g.legal_actions().contains(&Action::FinishAttackers));
    act(&mut g, Action::Attack { card });
    let saved = g.snapshot();
    act(&mut g, Action::FinishAttackers);
    let mut cancel = g.clone();
    act(&mut cancel, Action::AbortAttackPayment);
    assert_eq!(cancel.snapshot(), saved);
    let object = g.object_ref(foe);
    reject(&mut g, Action::ChooseAttackReturn { object });
    let object = g.object_ref(borrowed);
    branch(&mut g, Action::ChooseAttackReturn { object });
    assert_eq!(
        (g.object_view(borrowed).zone, g.object_view(borrowed).owner),
        (Zone::Hand, Q)
    );
    assert_eq!(g.state.attackers[0].card, card);
    assert!(g.object_view(card).tapped);
}

#[test]
fn kraken_uses_island_types_at_declaration_and_accepts_exact_power() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Kraken of the Straits", Zone::Battlefield);
    for name in ["Hallowed Fountain", "Island", "Forest"] {
        put(&mut g, P, name, Zone::Battlefield);
    }
    put(&mut g, Q, "Island", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Llanowar Elves", Zone::Battlefield);
    attack(&mut g, attacker);
    reject(&mut g, Action::Block { blocker, attacker });
    g.add_counter(blocker, CounterKind::PlusOne, 1);
    branch(&mut g, Action::Block { blocker, attacker });
    act(&mut g, Action::FinishBlockers);
    put(&mut g, P, "Island", Zone::Battlefield);
    assert_eq!(g.state.blocks.as_slice(), &[(blocker, attacker)]);
}

#[test]
fn tromokratis_loses_hexproof_for_combat_and_must_face_every_defender_or_none() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Tromokratis", Zone::Battlefield);
    let [first, second] = [(); 2].map(|_| put(&mut g, Q, "Bear Cub", Zone::Battlefield));
    assert!(g.keywords(attacker).contains(Keywords::HEXPROOF));
    attack(&mut g, attacker);
    assert!(!g.keywords(attacker).contains(Keywords::HEXPROOF));
    let mut blocked = g.clone();
    blocked.state.objects[second as usize].tapped = true;
    reject(
        &mut blocked,
        Action::Block {
            attacker,
            blocker: first,
        },
    );
    act(&mut blocked, Action::FinishBlockers);
    passes(&mut blocked);
    assert_eq!(blocked.state.players[1].life, 12);
    assert!(!blocked.keywords(attacker).contains(Keywords::HEXPROOF));
    act(
        &mut g,
        Action::Block {
            attacker,
            blocker: first,
        },
    );
    reject(&mut g, Action::FinishBlockers);
    act(
        &mut g,
        Action::Block {
            attacker,
            blocker: second,
        },
    );
    branch(&mut g, Action::FinishBlockers);
    assert_eq!(g.state.blocks.len(), 2);

    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Tromokratis", Zone::Battlefield);
    attack(&mut g, attacker);
    act(&mut g, Action::Block { blocker, attacker });
    act(&mut g, Action::FinishBlockers);
    assert!(!g.keywords(blocker).contains(Keywords::HEXPROOF));
    g.remove_from_combat(blocker, g.object_ref(blocker));
    assert!(g.keywords(blocker).contains(Keywords::HEXPROOF));
}

#[test]
fn vortex_can_compel_a_block_then_shuffle_its_last_known_blockers() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Vortex Elemental", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let idle = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let island = put(&mut g, P, "Island", Zone::Battlefield);
    let activate = |ability| Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    };
    let mut alone = g.clone();
    act(&mut alone, activate(0));
    pay(&mut alone);
    settle(&mut alone);
    assert!(alone.state.players[0].library.contains(&card));
    assert_eq!(alone.state.players[1].library, g.state.players[1].library);
    g.state.players[0].mana = [0, 2, 0, 0, 0, 3];
    act(&mut g, activate(1));
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(blocker),
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    let mut unable = g.clone();
    unable.state.objects[blocker as usize].tapped = true;
    attack(&mut unable, card);
    act(&mut unable, Action::FinishBlockers);

    attack(&mut g, card);
    reject(&mut g, Action::FinishBlockers);
    act(
        &mut g,
        Action::Block {
            blocker,
            attacker: card,
        },
    );
    act(&mut g, Action::FinishBlockers);
    act(&mut g, Action::TapMana { card: island });
    act(&mut g, activate(0));
    pay(&mut g);
    for removed in [true, false] {
        let mut child = g.clone();
        if removed {
            child.move_object(card, Zone::Graveyard);
        }
        act(&mut child, Action::Pass);
        branch(&mut child, Action::Pass);
        assert_eq!(child.state.players[0].library.contains(&card), !removed);
        assert!(child.state.players[1].library.contains(&blocker));
        assert_eq!(child.object_view(idle).zone, Zone::Battlefield);
        for viewer in [P, Q] {
            assert!(
                !child
                    .observe(viewer)
                    .objects
                    .iter()
                    .any(|view| view.id == blocker)
            );
        }
    }
}

#[test]
fn chimera_retargets_under_new_control_without_casting_and_keeps_untargeted_permanents() {
    let mut g = scenario(P);
    let source = put(&mut g, Q, "Perplexing Chimera", Zone::Battlefield);
    let vanguard = put(&mut g, Q, "Vanguard of Brimaz", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut g, P, "Crypsis", Zone::Hand);
    for id in [bear, vanguard] {
        g.state.objects[id as usize].tapped = true;
    }
    let mut untargeted = g.clone();
    let giant = put(&mut untargeted, P, "Hill Giant", Zone::Hand);
    cast(&mut untargeted, giant, None);
    let mut gone = untargeted.clone();
    gone.move_object(source, Zone::Graveyard);
    settle(&mut gone);
    assert_eq!(gone.object_view(giant).controller, P);
    passes(&mut untargeted);
    branch(&mut untargeted, Action::ChooseOptional { accept: true });
    settle(&mut untargeted);
    assert_eq!(untargeted.object_view(giant).controller, Q);
    assert_eq!(untargeted.object_view(source).controller, P);
    cast(&mut g, spell, Some(Target::Card(bear)));
    passes(&mut g);
    let mut declined = g.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert!(!declined.object_view(bear).tapped);
    branch(&mut g, Action::ChooseOptional { accept: true });
    assert_eq!(g.object_view(source).controller, P);
    assert_eq!(g.object_view(spell).controller, Q);
    let mut unchanged = g.clone();
    act(&mut unchanged, Action::FinishStackTargets);
    settle(&mut unchanged);
    assert!(unchanged.object_view(bear).tapped);
    let change = |id| Action::SetStackTarget {
        index: 0,
        target: Target::Card(id),
    };
    reject(&mut g, change(source));
    branch(&mut g, change(vanguard));
    act(&mut g, Action::FinishStackTargets);
    settle(&mut g);
    assert!(!g.object_view(vanguard).tapped);
    assert_eq!(g.controlled_token_ids(Q).count(), 0);
    assert_eq!(
        (g.object_view(spell).owner, g.object_view(spell).zone),
        (P, Zone::Graveyard)
    );
}

#[test]
fn wave_spares_four_sea_types_but_returns_merfolk_and_borrowed_creatures() {
    let mut g = scenario(P);
    let safe = [
        "Tromokratis",
        "Stormtide Leviathan",
        "Sea-Dasher Octopus",
        "Floodtide Serpent",
        "Island",
    ]
    .map(|name| put(&mut g, Q, name, Zone::Battlefield));
    let borrowed = put(&mut g, Q, "Merfolk of the Pearl Trident", Zone::Battlefield);
    g.state.objects[borrowed as usize].controller = P;
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut g, P, "Whelming Wave", Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    for id in safe {
        assert_eq!(g.object_view(id).zone, Zone::Battlefield);
    }
    for id in [borrowed, enemy] {
        assert_eq!(
            (g.object_view(id).zone, g.object_view(id).owner),
            (Zone::Hand, Q)
        );
    }
}

fn exchange_back(g: &mut Game, chimeras: [CardId; 2]) {
    let second = chimeras
        .into_iter()
        .find(|&id| g.object_view(id).controller == Q)
        .unwrap();
    // The second trigger remains Q's even though P gains its source.
    let theft = put(g, P, "Turn Against", Zone::Hand);
    cast(g, theft, Some(Target::Card(second)));
    passes(g);
    branch(g, Action::ChooseOptional { accept: false });
    passes(g);
    assert_eq!(g.object_view(second).controller, P);
    passes(g);
    assert_eq!(g.actor(), Some(Q));
    branch(g, Action::ChooseOptional { accept: true });
    assert_eq!(g.object_view(second).controller, Q);
}

#[test]
fn chimeras_remember_a_face_down_spell_only_after_controlling_it() {
    let mut g = scenario(P);
    let chimeras = [(); 2].map(|_| put(&mut g, Q, "Perplexing Chimera", Zone::Battlefield));
    let card = put(&mut g, P, "Rattleclaw Mystic", Zone::Hand);
    let mystic = Card::from_name("Rattleclaw Mystic").unwrap();
    act(&mut g, Action::AnnounceMorph { card });
    pay(&mut g);
    for _ in 0..2 {
        if matches!(g.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
        }
    }
    passes(&mut g);
    let private = g.snapshot();
    assert_eq!(g.observe(P).face_down_spells[0].underlying, Some(mystic));
    assert_eq!(g.observe(Q).face_down_spells[0].underlying, None);
    branch(&mut g, Action::ChooseOptional { accept: true });
    assert_eq!(g.observe(Q).face_down_spells[0].underlying, Some(mystic));
    exchange_back(&mut g, chimeras);
    let viewed = g.observe(Q);
    assert_eq!(viewed.stack[0].controller, P);
    assert_eq!(viewed.face_down_spells[0].underlying, Some(mystic));
    settle(&mut g);
    for viewer in [P, Q] {
        let face = g.observe(viewer).face_down_permanents[0];
        assert_eq!(face.underlying, Some(mystic));
        assert_eq!(g.object_view(face.object.card).controller, P);
    }
    g.restore(&private).unwrap();
    for _ in 0..2 {
        assert_eq!(g.observe(Q).face_down_spells[0].underlying, None);
        branch(&mut g, Action::ChooseOptional { accept: false });
        passes(&mut g);
    }
    assert_eq!(g.observe(Q).face_down_permanents[0].underlying, None);
}

#[test]
fn a_second_chimera_exchange_cannot_restore_suspend_haste() {
    let mut g = scenario(P);
    let chimeras = [(); 2].map(|_| put(&mut g, Q, "Perplexing Chimera", Zone::Battlefield));
    let card = put(&mut g, P, "Durkwood Baloth", Zone::Hand);
    let object = g.object_ref(card);
    act(&mut g, Action::AnnounceSuspend { object });
    act(
        &mut g,
        Action::PaySuspend {
            payment: [0, 0, 0, 0, 1, 0],
        },
    );
    g.pay_counters(card, &Counters::of(CounterKind::Time, 5));
    g.give_priority();
    for _ in 0..6 {
        if matches!(g.state.pending, Pending::ResolutionCasts { .. }) {
            break;
        }
        choose(&mut g, |a| {
            matches!(a, Action::Pass | Action::PutTrigger { .. })
        });
    }
    let object = g.object_ref(card);
    branch(
        &mut g,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    pay(&mut g);
    act(&mut g, Action::FinishResolutionCasts);
    for _ in 0..2 {
        if matches!(g.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
        }
    }
    passes(&mut g);
    assert!(g.keywords(card).contains(Keywords::HASTE));
    let mut retained = g.clone();
    for _ in 0..2 {
        act(&mut retained, Action::ChooseOptional { accept: false });
        passes(&mut retained);
    }
    assert!(retained.keywords(card).contains(Keywords::HASTE));
    branch(&mut g, Action::ChooseOptional { accept: true });
    assert!(!g.keywords(card).contains(Keywords::HASTE));
    exchange_back(&mut g, chimeras);
    assert_eq!(g.object_view(card).controller, P);
    assert!(!g.keywords(card).contains(Keywords::HASTE));
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Battlefield);
    assert!(!g.keywords(card).contains(Keywords::HASTE));
}
