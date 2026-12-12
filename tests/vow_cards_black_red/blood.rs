use super::*;

#[test]
fn blood_permanents_create_their_printed_cohorts_and_drain_or_gain_life() {
    let p = Player::P0;
    let mut g = scenario(p);
    cast_named(&mut g, p, "Gluttonous Guest", None);
    settle(&mut g);
    let guest_blood = tokens(&g, p, BLOOD);
    assert_eq!(guest_blood.len(), 1);
    let epicure = cast_named(&mut g, p, "Voldaren Epicure", None);
    settle(&mut g);
    assert_eq!(life_total(&g, p.other()), 19);
    assert_eq!(tokens(&g, p, BLOOD).len(), 2);
    assert_eq!(stats(&g, epicure), (1, 1));
    let celebrants = cast_named(&mut g, p, "Falkenrath Celebrants", None);
    settle(&mut g);
    assert_eq!(tokens(&g, p, BLOOD).len(), 4);
    assert!(g.keywords(celebrants).contains(Keywords::MENACE));
    g.sacrifice_batch(&[(p, guest_blood[0])]);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(life_total(&g, p), 21);
}

#[test]
fn blood_spells_apply_their_effects_before_creating_tokens() {
    let p = Player::P1;
    let mut g = scenario(p);
    let discussion = cast_named(&mut g, p, "Pointed Discussion", None);
    let before = g.hand_count(p);
    settle(&mut g);
    assert_eq!(g.object_view(discussion).zone, Zone::Graveyard);
    assert_eq!(g.hand_count(p), before + 2);
    assert_eq!(life_total(&g, p), 18);
    assert_eq!(tokens(&g, p, BLOOD).len(), 1);
    cast_named(&mut g, p, "Vampire's Kiss", Some(Target::Player(p.other())));
    settle(&mut g);
    assert_eq!((life_total(&g, p), life_total(&g, p.other())), (20, 18));
    assert_eq!(tokens(&g, p, BLOOD).len(), 3);
    let thrall = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    g.state.objects[thrall as usize].tapped = true;
    cast_named(&mut g, p, "Bloody Betrayal", Some(Target::Card(thrall)));
    settle(&mut g);
    assert_eq!(g.object_view(thrall).controller, p);
    assert!(!g.object_view(thrall).tapped);
    assert!(g.keywords(thrall).contains(Keywords::HASTE));
    let vamp = put(&mut g, p.other(), "Voldaren Epicure", Zone::Battlefield);
    let nonvamp = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    cast_named(&mut g, p, "Vampires' Vengeance", None);
    settle(&mut g);
    assert_eq!(g.object_view(vamp).zone, Zone::Battlefield);
    assert_eq!(g.object_view(nonvamp).zone, Zone::Graveyard);
    assert_eq!(g.object_view(thrall).damage, 2);
    assert_eq!(tokens(&g, p, BLOOD).len(), 5);
    cast_named(&mut g, p, "Grisly Ritual", Some(Target::Card(vamp)));
    let mut fizzled = g.clone();
    fizzled.move_object(vamp, Zone::Hand);
    settle(&mut fizzled);
    assert_eq!(tokens(&fizzled, p, BLOOD).len(), 5);
    settle(&mut g);
    assert_eq!(g.object_view(vamp).zone, Zone::Graveyard);
    assert_eq!(tokens(&g, p, BLOOD).len(), 7);
    g.finish_cleanup();
    assert_eq!(g.object_view(thrall).controller, p.other());
}

#[test]
fn blood_attackers_choose_whether_to_pay_and_combat_damage_creates_blood() {
    let p = Player::P0;
    for (name, shape, paid_shape, draws) in [
        ("Bloodcrazed Socialite", (3, 3), (5, 5), 0),
        ("Wedding Security", (4, 4), (5, 5), 1),
    ] {
        let mut g = scenario(p);
        let source = cast_named(&mut g, p, name, None);
        settle(&mut g);
        if name == "Wedding Security" {
            spawn(&mut g, p, BLOOD, Zone::Battlefield);
        } else {
            assert!(g.keywords(source).contains(Keywords::MENACE));
        }
        let [blood] = tokens(&g, p, BLOOD)[..] else {
            panic!("one Blood for the attack")
        };
        g.state.objects[source as usize].summoning_sick = false;
        declared_attack(&mut g, &[source]);
        pass_pair(&mut g);
        let mut declined = g.clone();
        act(&mut declined, Action::DeclineEffectPayment);
        settle(&mut declined);
        assert_eq!(stats(&declined, source), shape);
        assert_eq!(tokens(&declined, p, BLOOD).len(), 1);
        let hand = g.hand_count(p);
        let object = g.object_ref(blood);
        act(&mut g, Action::Sacrifice { object });
        settle(&mut g);
        assert_eq!(stats(&g, source), paid_shape);
        assert_eq!(g.hand_count(p), hand + draws);
        assert!(tokens(&g, p, BLOOD).is_empty());
        g.finish_cleanup();
        assert_eq!(
            stats(&g, source),
            if draws == 0 { shape } else { paid_shape }
        );
    }
    let mut g = scenario(p);
    let guest = put(&mut g, p, "Belligerent Guest", Zone::Battlefield);
    assert!(g.keywords(guest).contains(Keywords::TRAMPLE));
    damage(&mut g, guest, Target::Player(p.other()), 3, false);
    settle(&mut g);
    assert!(tokens(&g, p, BLOOD).is_empty());
    damage(&mut g, guest, Target::Player(p.other()), 3, true);
    settle(&mut g);
    assert_eq!(tokens(&g, p, BLOOD).len(), 1);
}
