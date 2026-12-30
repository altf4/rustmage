//! Distinguish cast, entry, departure and damage events.
use crate::flows::{advance, attack, resolve, start_step, tokens};
use crate::keywords::{pass_pair, pay_activation, triggered};
use crate::support::*;
use crate::triggered::play;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

fn cast_by(g: &mut Game, who: Player, name: &str) {
    let spell = put(g, who, name, Zone::Hand);
    cast(g, spell, None);
}

fn cannot_block(g: &mut Game, attacker: CardId, blocker: CardId) {
    put(g, Q, "Bear Cub", Zone::Battlefield);
    attack(g, attacker);
    advance(g, |g| g.state.pending == Pending::Blockers);
    reject(g, Action::Block { attacker, blocker });
}

#[test]
fn noncreature_instant_and_creature_cast_triggers() {
    for name in [
        "Seeker of the Way",
        "Cathar's Companion",
        "Elusive Spellfist",
        "Erebor Flamesmith",
        "Jackalope Herd",
        "Kiln Fiend",
        "Student of Ojutai",
        "Prescient Chimera",
        "Skittering Horror",
        "Skittering Skirge",
        "TVA Bureaucrat",
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        let before = stats(&g, id);
        cast_by(&mut g, P, "Bear Cub");
        resolve(&mut g);
        if name == "Jackalope Herd" {
            assert_eq!(g.object_view(id).zone, Zone::Hand);
            continue;
        }
        if matches!(name, "Skittering Horror" | "Skittering Skirge") {
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
            continue;
        }
        assert_eq!(stats(&g, id), before);
        let card = put(&mut g, P, "Island", Zone::Library);
        cast_by(&mut g, P, "Divination");
        if name == "Prescient Chimera" {
            pass_pair(&mut g);
            act(
                &mut g,
                Action::ArrangeLibrary {
                    card,
                    destination: LibraryDestination::Bottom,
                },
            );
        }
        resolve(&mut g);
        match name {
            "Seeker of the Way" => {
                assert_eq!(stats(&g, id), (3, 3));
                assert!(g.keywords(id).contains(Keywords::LIFELINK));
            }
            "Cathar's Companion" => assert!(g.keywords(id).contains(Keywords::INDESTRUCTIBLE)),
            "Erebor Flamesmith" => assert_eq!(g.state.players[Q.index()].life, 19),
            "Kiln Fiend" => assert_eq!(stats(&g, id), (4, 2)),
            "Student of Ojutai" => assert_eq!(g.state.players[P.index()].life, 22),
            "Prescient Chimera" => {
                assert_eq!(g.state.players[P.index()].library.first(), Some(&card))
            }
            _ => {
                assert_eq!(stats(&g, id), (2, 3));
                assert!(g.keywords(id).contains(Keywords::CANT_BE_BLOCKED));
            }
        }
    }
}

#[test]
fn cast_triggers_check_the_color_and_caster() {
    for (name, spell) in [
        ("Bog Gnarr", "Walking Corpse"),
        ("Glade Gnarr", "Merfolk of the Pearl Trident"),
        ("Citanul Druid", "Ornithopter"),
    ] {
        let mut g = scenario(Q);
        let id = put(&mut g, P, name, Zone::Battlefield);
        let old = stats(&g, id);
        cast_by(&mut g, Q, "Bear Cub");
        resolve(&mut g);
        assert_eq!(stats(&g, id), old);
        cast_by(&mut g, Q, spell);
        resolve(&mut g);
        if name == "Citanul Druid" {
            assert_eq!(g.object_view(id).counters.plus_one, 1);
        } else {
            assert_eq!(stats(&g, id), (old.0 + 2, old.1 + 2));
        }
    }
    for (name, color_a, color_b, kw) in [
        (
            "Emberstrike Duo",
            "Walking Corpse",
            "Gray Ogre",
            Keywords::FIRST_STRIKE,
        ),
        (
            "Safehold Duo",
            "Bear Cub",
            "Savannah Lions",
            Keywords::VIGILANCE,
        ),
        (
            "Thistledown Duo",
            "Savannah Lions",
            "Merfolk of the Pearl Trident",
            Keywords::FLYING,
        ),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        let (p, t) = stats(&g, id);
        cast_by(&mut g, P, color_a);
        resolve(&mut g);
        assert_eq!(stats(&g, id), (p + 1, t + 1));
        assert!(!g.keywords(id).contains(kw));
        cast_by(&mut g, P, color_b);
        resolve(&mut g);
        assert!(g.keywords(id).contains(kw));
    }
    let mut g = scenario(P);
    put(&mut g, P, "God-Pharaoh's Faithful", Zone::Battlefield);
    for (spell, life) in [("Bear Cub", 20), ("Gray Ogre", 21), ("Baleful Strix", 22)] {
        cast_by(&mut g, P, spell);
        resolve(&mut g);
        assert_eq!(g.state.players[P.index()].life, life);
    }
    let mut g = scenario(P);
    put(&mut g, P, "Etherium Spinner", Zone::Battlefield);
    cast_by(&mut g, P, "Gray Ogre");
    resolve(&mut g);
    assert!(tokens(&g, P, Card::from_catalogue_id(5266)).is_empty());
    cast_by(&mut g, P, "Shimmerscale Drake");
    resolve(&mut g);
    assert_eq!(tokens(&g, P, Card::from_catalogue_id(5266)).len(), 1);
    let mut g = scenario(P);
    let spy = put(&mut g, P, "Mirran Spy", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.state.objects[spy as usize].tapped = true;
    cast_by(&mut g, P, "Ornithopter");
    triggered(&mut g, &[Target::Card(spy)]);
    assert!(!g.object_view(spy).tapped);
    let jester = put(&mut g, P, "Goblin Battle Jester", Zone::Battlefield);
    cast_by(&mut g, P, "Gray Ogre");
    triggered(&mut g, &[Target::Card(enemy)]);
    cannot_block(&mut g, jester, enemy);
    let mut g = scenario(Q);
    put(&mut g, P, "Dreamspoiler Witches", Zone::Battlefield);
    let other = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    act(&mut g, Action::Pass);
    let shock = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Player(Q)));
    triggered(&mut g, &[Target::Card(other)]);
    assert_eq!(stats(&g, other), (1, 1));
}

#[test]
fn a_changeling_spell_meets_each_applicable_type_filter() {
    for name in [
        "Kami of Fire's Roar",
        "Kami of Tattered Shoji",
        "Kami of the Hunt",
        "Scaled Hulk",
        "Soul of Magma",
        "Teller of Tales",
        "Lys Alana Bowmaster",
        "Lys Alana Huntmaster",
        "Elvish Handservant",
        "Quill-Slinger Boggart",
        "Battlewand Oak",
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        let foe = put(&mut g, Q, "Shimmerscale Drake", Zone::Battlefield);
        let aim = match name {
            "Quill-Slinger Boggart" => Some(Target::Player(Q)),
            "Kami of Fire's Roar" | "Soul of Magma" | "Teller of Tales" | "Lys Alana Bowmaster" => {
                Some(Target::Card(foe))
            }
            _ => None,
        };
        cast_by(&mut g, P, "Woodland Changeling");
        triggered(&mut g, aim.as_slice());
        match name {
            "Kami of Fire's Roar" => cannot_block(&mut g, id, foe),
            "Kami of Tattered Shoji" => assert!(g.keywords(id).contains(Keywords::FLYING)),
            "Kami of the Hunt" => assert_eq!(stats(&g, id), (3, 3)),
            "Scaled Hulk" => assert_eq!(stats(&g, id), (6, 6)),
            "Soul of Magma" => assert_eq!(g.object_view(foe).damage, 1),
            "Teller of Tales" => assert!(g.object_view(foe).tapped),
            "Lys Alana Bowmaster" => assert_eq!(g.object_view(foe).damage, 2),
            "Lys Alana Huntmaster" => {
                assert_eq!(tokens(&g, P, Card::from_catalogue_id(5310)).len(), 1)
            }
            "Elvish Handservant" => assert_eq!(g.object_view(id).counters.plus_one, 1),
            "Quill-Slinger Boggart" => assert_eq!(g.state.players[Q.index()].life, 19),
            _ => {
                assert_eq!(stats(&g, id), (3, 5));
                let card = put(&mut g, P, "Forest", Zone::Hand);
                act(&mut g, Action::PlayLand { card });
                resolve(&mut g);
                assert_eq!(stats(&g, id), (5, 7));
            }
        }
    }
}

#[test]
fn spells_can_offer_a_one_mana_payment() {
    for (name, spell) in [
        ("Apothecary Initiate", "Savannah Lions"),
        ("Drowner Initiate", "Merfolk of the Pearl Trident"),
        ("Intimidator Initiate", "Gray Ogre"),
        ("Nurturer Initiate", "Bear Cub"),
        ("Smolder Initiate", "Walking Corpse"),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        cast_by(&mut g, P, spell);
        match name {
            "Drowner Initiate" | "Smolder Initiate" => act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Player(Q),
                },
            ),
            "Intimidator Initiate" | "Nurturer Initiate" => act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(foe),
                },
            ),
            _ => {}
        }
        pass_pair(&mut g);
        let mut declined = g.clone();
        act(&mut declined, Action::DeclineResolutionMana);
        resolve(&mut declined);
        assert_eq!(declined.state.players[P.index()].life, 20);
        assert_eq!(declined.state.players[Q.index()].life, 20);
        choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
        resolve(&mut g);
        match name {
            "Apothecary Initiate" => assert_eq!(g.state.players[P.index()].life, 21),
            "Drowner Initiate" => assert_eq!(g.state.players[Q.index()].library.len(), 6),
            "Intimidator Initiate" => cannot_block(&mut g, id, foe),
            "Nurturer Initiate" => assert_eq!(stats(&g, foe), (3, 3)),
            _ => assert_eq!(g.state.players[Q.index()].life, 19),
        }
    }
}

#[test]
fn entry_triggers_filter_by_controller_and_card_type() {
    for name in [
        "Essence Warden",
        "Midnight Guard",
        "Soul Warden",
        "Soul's Attendant",
        "Wretched Anurid",
        "Mogg Bombers",
        "Glaze Fiend",
        "Leonin Elder",
        "Reckless Fireweaver",
        "Salivating Gremlins",
        "Weldfast Wingsmith",
        "Herd Gnarr",
        "Kruin Striker",
        "Molten Gatekeeper",
        "Foundry Street Denizen",
        "Ivy Lane Denizen",
        "Court Street Denizen",
        "Binding Mummy",
        "Mummy Paramount",
        "Wirewood Savage",
        "Woodland Liege",
        "Godtracker of Jund",
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        let target = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        if name == "Midnight Guard" {
            g.state.objects[id as usize].tapped = true;
        }
        let spell = match name {
            "Foundry Street Denizen" => "Gray Ogre",
            "Ivy Lane Denizen" => "Bear Cub",
            "Court Street Denizen" => "Savannah Lions",
            "Binding Mummy" | "Mummy Paramount" | "Wirewood Savage" | "Woodland Liege" => {
                "Woodland Changeling"
            }
            "Godtracker of Jund" => "Colossal Dreadmaw",
            _ => "Ornithopter",
        };
        let aim = match name {
            "Mogg Bombers" => Some(Target::Player(Q)),
            "Ivy Lane Denizen" | "Court Street Denizen" | "Binding Mummy" => {
                Some(Target::Card(target))
            }
            _ => None,
        };
        let (a, b) = stats(&g, id);
        cast_by(&mut g, P, spell);
        triggered(&mut g, aim.as_slice());
        match name {
            "Essence Warden" | "Soul Warden" | "Soul's Attendant" | "Leonin Elder" => {
                assert_eq!(g.state.players[P.index()].life, 21, "{name}")
            }
            "Midnight Guard" => assert!(!g.object_view(id).tapped),
            "Wretched Anurid" => assert_eq!(g.state.players[P.index()].life, 19),
            "Mogg Bombers" => {
                assert_eq!(g.state.players[Q.index()].life, 17);
                assert_eq!(g.object_view(id).zone, Zone::Graveyard);
            }
            "Glaze Fiend" | "Herd Gnarr" => assert_eq!(stats(&g, id), (a + 2, b + 2)),
            "Reckless Fireweaver" | "Molten Gatekeeper" => {
                assert_eq!(g.state.players[Q.index()].life, 19)
            }
            "Salivating Gremlins" | "Kruin Striker" => {
                assert_eq!(
                    stats(&g, id),
                    (a + if name == "Kruin Striker" { 1 } else { 2 }, b)
                );
                assert!(g.keywords(id).contains(Keywords::TRAMPLE));
            }
            "Weldfast Wingsmith" => assert!(g.keywords(id).contains(Keywords::FLYING)),
            "Foundry Street Denizen" => assert_eq!(stats(&g, id), (a + 1, b)),
            "Ivy Lane Denizen" => assert_eq!(g.object_view(target).counters.plus_one, 1),
            "Court Street Denizen" | "Binding Mummy" => assert!(g.object_view(target).tapped),
            "Mummy Paramount" => assert_eq!(stats(&g, id), (a + 1, b + 1)),
            "Wirewood Savage" | "Woodland Liege" => {
                assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1)
            }
            _ => assert_eq!(g.object_view(id).counters.plus_one, 1),
        }
    }
    let mut g = scenario(P);
    let gatekeeper = put(&mut g, P, "Molten Gatekeeper", Zone::Graveyard);
    pay_activation(&mut g, gatekeeper, 0, [0, 0, 0, 1, 0, 0], None);
    resolve(&mut g);
    assert!(g.object_view(gatekeeper).exile_on_exit);
    assert_eq!(g.state.players[Q.index()].life, 20);
    cast_by(&mut g, P, "Ornithopter");
    resolve(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 19);
}

#[test]
fn death_and_departure_events_check_what_left() {
    for name in [
        "Deathgreeter",
        "Fangren Marauder",
        "Fleshmad Steed",
        "Guardian Kirin",
        "Hissing Iguanar",
        "Selhoff Occultist",
        "Warteye Witch",
        "Vengeful Dead",
        "Dross Scorpion",
        "Flaming Fist Officer",
        "Ninth Bridge Patrol",
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        if name == "Vengeful Dead" {
            let mut kindred = g.clone();
            let artifact = put(&mut kindred, Q, "Firdoch Core", Zone::Battlefield);
            assert!(kindred.has_subtype(artifact, "Zombie"));
            assert!(!kindred.is_creature(artifact));
            kindred.move_object(artifact, Zone::Graveyard);
            resolve(&mut kindred);
            assert_eq!(kindred.state.players[Q.index()].life, 19);
            // Its own death is independent of its last creature types.
            let mut stripped = g.clone();
            let changeling = put(&mut stripped, P, "Amoeboid Changeling", Zone::Battlefield);
            super::permanents::activate(&mut stripped, changeling, 1, Some(Target::Card(id)));
            assert!(!stripped.has_subtype(id, "Zombie"));
            stripped.move_object(id, Zone::Graveyard);
            resolve(&mut stripped);
            assert_eq!(stripped.state.players[Q.index()].life, 19);
        }
        let victim = put(
            &mut g,
            P,
            if name == "Vengeful Dead" {
                "Walking Corpse"
            } else {
                "Ornithopter"
            },
            Zone::Battlefield,
        );
        let artifact = put(&mut g, P, "Manakin", Zone::Battlefield);
        g.state.objects[artifact as usize].tapped = true;
        let exile = matches!(name, "Flaming Fist Officer" | "Ninth Bridge Patrol");
        let card = put(&mut g, P, "Swamp", Zone::Library);
        g.move_object(victim, if exile { Zone::Exile } else { Zone::Graveyard });
        if name == "Warteye Witch" {
            g.prepare_triggers();
            pass_pair(&mut g);
            act(
                &mut g,
                Action::ArrangeLibrary {
                    card,
                    destination: LibraryDestination::Bottom,
                },
            );
            resolve(&mut g);
            assert_eq!(g.state.players[P.index()].library.first(), Some(&card));
            continue;
        }
        let aim = match name {
            "Selhoff Occultist" | "Hissing Iguanar" => Some(Target::Player(Q)),
            "Dross Scorpion" => Some(Target::Card(artifact)),
            _ => None,
        };
        triggered(&mut g, aim.as_slice());
        match name {
            "Deathgreeter" => assert_eq!(g.state.players[P.index()].life, 21),
            "Fangren Marauder" => assert_eq!(g.state.players[P.index()].life, 25),
            "Fleshmad Steed" => assert!(g.object_view(id).tapped),
            "Hissing Iguanar" | "Vengeful Dead" => assert_eq!(g.state.players[Q.index()].life, 19),
            "Selhoff Occultist" => assert_eq!(g.state.players[Q.index()].library.len(), 7),
            "Dross Scorpion" => assert!(!g.object_view(artifact).tapped),
            _ => assert_eq!(g.object_view(id).counters.plus_one, 1, "{name}"),
        }
    }
}

#[test]
fn life_and_damage_events_use_the_amount_actually_dealt() {
    for (name, us, them) in [
        ("Dromad Purebred", 21, 20),
        ("Filthy Cur", 18, 20),
        ("Jackal Pup", 18, 20),
        ("Mockingbird, Bobbi Morse", 20, 20),
        ("Shinka Gatekeeper", 18, 20),
        ("Sun-Crowned Hunters", 20, 17),
        ("Wall of Hope", 22, 20),
        ("Coalhauler Swine", 18, 18),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        let shock = put(&mut g, P, "Shock", Zone::Hand);
        cast(&mut g, shock, Some(Target::Card(id)));
        triggered(
            &mut g,
            (name == "Sun-Crowned Hunters")
                .then_some(Target::Player(Q))
                .as_slice(),
        );
        assert_eq!(g.state.players[P.index()].life, us, "{name}");
        assert_eq!(g.state.players[Q.index()].life, them, "{name}");
        if name == "Mockingbird, Bobbi Morse" {
            assert_eq!(g.object_view(id).counters.plus_one, 1);
        }
    }
}

#[test]
fn life_gain_grants_the_printed_keyword() {
    for (name, keyword) in [
        ("Kalastria Nightwatch", Keywords::FLYING),
        ("Nirkana Assassin", Keywords::DEATHTOUCH),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        assert!(!g.keywords(id).contains(keyword));
        cast_by(&mut g, P, "Devout Monk");
        resolve(&mut g);
        assert!(g.keywords(id).contains(keyword));
    }
}

#[test]
fn dealing_damage_triggers_life_gain() {
    for (name, damage, step) in [
        ("Kjeldoran Gargoyle", 3, Step::FirstStrikeDamage),
        ("Mourning Thrull", 1, Step::CombatDamage),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        attack(&mut g, id);
        advance(&mut g, |g| g.state.step == step);
        assert_eq!(g.state.players[Q.index()].life, 20 - damage);
        assert_eq!(g.state.players[P.index()].life, 20);
        resolve(&mut g);
        assert_eq!(g.state.players[P.index()].life, 20 + damage);
    }
}

#[test]
fn sengir_creatures_remember_damage_to_the_dying_blocker() {
    for name in ["Sengir Bats", "Sengir Vampire"] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, name, Zone::Battlefield);
        let blocker = put(&mut g, Q, "Ornithopter", Zone::Battlefield);
        attack(&mut g, attacker);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        act(&mut g, Action::Block { attacker, blocker });
        act(&mut g, Action::FinishBlockers);
        advance(&mut g, |g| g.state.step == Step::CombatDamage);
        if name == "Sengir Bats" {
            assert_eq!(g.object_view(blocker).damage, 1);
            g.state.players[P.index()].mana = [0, 0, 0, 1, 0, 0];
            let shock = put(&mut g, P, "Shock", Zone::Hand);
            cast(&mut g, shock, Some(Target::Card(blocker)));
        }
        resolve(&mut g);
        assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
        assert_eq!(g.object_view(attacker).counters.plus_one, 1, "{name}");
    }
}

#[test]
fn optional_untaps_skip_an_untapped_or_departed_source() {
    for (name, spell) in [
        ("Nettle Sentinel", "Bear Cub"),
        ("Battered Golem", "Ornithopter"),
    ] {
        let mut g = scenario(P);
        let source = put(&mut g, P, name, Zone::Battlefield);
        cast_by(&mut g, P, spell);
        if name == "Battered Golem" {
            pass_pair(&mut g);
        }
        assert!(matches!(
            g.state.stack.last().unwrap().kind,
            StackKind::TriggeredAbility { .. }
        ));
        let mut gone = g.clone();
        gone.move_object(source, Zone::Graveyard);
        resolve(&mut gone);
        assert_eq!(gone.object_view(source).zone, Zone::Graveyard);
        resolve(&mut g);
        assert!(!g.object_view(source).tapped);
    }
}

#[test]
fn untap_restrictions_still_allow_triggered_untaps() {
    for name in [
        "Brass Gnat",
        "Brass Man",
        "Goblin War Wagon",
        "Battered Golem",
        "Nettle Sentinel",
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        g.state.objects[id as usize].tapped = true;
        g.begin_step(Step::Untap);
        assert!(!g.untap_active_player());
        assert!(g.object_view(id).tapped);
        if matches!(name, "Battered Golem" | "Nettle Sentinel") {
            start_step(&mut g, Step::Main1);
            g.state.players[P.index()].mana = [3; 6];
            cast_by(
                &mut g,
                P,
                if name == "Battered Golem" {
                    "Ornithopter"
                } else {
                    "Bear Cub"
                },
            );
            triggered(&mut g, &[]);
        } else {
            start_step(&mut g, Step::Upkeep);
            let payment = [
                0,
                0,
                0,
                0,
                0,
                if name == "Goblin War Wagon" { 2 } else { 1 },
            ];
            g.state.players[P.index()].mana = payment;
            pass_pair(&mut g);
            let mut decline = g.clone();
            act(&mut decline, Action::DeclineResolutionMana);
            resolve(&mut decline);
            assert!(decline.object_view(id).tapped);
            act(&mut g, Action::PayResolutionMana { payment });
            resolve(&mut g);
        }
        assert!(!g.object_view(id).tapped, "{name}");
    }
}

#[test]
fn sacrifice_triggers_do_not_require_a_death() {
    let mut g = scenario(P);
    let beetle = put(&mut g, P, "Mortician Beetle", Zone::Battlefield);
    let fly = put(&mut g, P, "Giant Fly", Zone::Battlefield);
    let id = play(&mut g, "Burdened Aerialist");
    resolve(&mut g);
    let treasure = tokens(&g, P, Card::from_catalogue_id(5302))[0];
    choose(
        &mut g,
        |a| matches!(a, Action::ActivateMana{card,..} if *card==treasure),
    );
    resolve(&mut g);
    assert!(g.keywords(id).contains(Keywords::FLYING));
    assert_eq!(stats(&g, fly), (3, 2));
    assert_eq!(g.object_view(beetle).counters.plus_one, 0);
    play(&mut g, "Nest Invader");
    resolve(&mut g);
    let spawn = tokens(&g, P, Card::from_catalogue_id(13274))[0];
    choose(
        &mut g,
        |a| matches!(a, Action::ActivateMana{card,..} if *card==spawn),
    );
    triggered(&mut g, &[]);
    assert_eq!(g.object_view(beetle).counters.plus_one, 1);
    assert_eq!(stats(&g, fly), (4, 2));
}

#[test]
fn discarding_for_cycling_can_trigger_life_gain() {
    let mut g = scenario(P);
    put(&mut g, P, "Confessor", Zone::Battlefield);
    let id = put(&mut g, P, "Moaning Wall", Zone::Hand);
    pay_activation(&mut g, id, 0, [0, 0, 0, 0, 0, 2], None);
    triggered(&mut g, &[]);
    assert_eq!(g.state.players[P.index()].life, 21);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn tapping_a_merfolk_can_gain_life() {
    let mut g = scenario(P);
    put(&mut g, P, "Judge of Currents", Zone::Battlefield);
    let id = put(&mut g, P, "Merfolk of the Pearl Trident", Zone::Battlefield);
    attack(&mut g, id);
    triggered(&mut g, &[]);
    assert_eq!(g.state.players[P.index()].life, 21);
}
